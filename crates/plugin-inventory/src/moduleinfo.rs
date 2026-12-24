//! Bounded JSON5 parsing and allowlisted VST3 `moduleinfo.json` extraction.
//!
//! The in-house parser never evaluates code, never accepts `NaN`/`Infinity`,
//! and enforces explicit depth, token, string, numeric, class-count, and
//! sub-category bounds. Only allowlisted fields are copied out of the parsed
//! document; unknown fields such as URLs, e-mail addresses, snapshots, and raw
//! JSON text are discarded.
//!
//! Parser choice record: this slice deliberately uses an in-house bounded
//! parser rather than adding a JSON5 crate. The workspace had no JSON5 parser,
//! and a zero-dependency pure parser keeps the supply-chain/license surface
//! unchanged. The tradeoff is a documented JSON5 subset and deterministic
//! mutation/property tests; see `README.md` for the full rationale and review
//! record.

use crate::budgets::InventoryBudgets;
use crate::model::{DeclaredClass, MetadataStatus, ModuleInfo, ModuleInfoLocation};
use crate::normalize::{CanonicalClassUid, derive_plugin_kind, normalize_display_text_limited};
use std::collections::{BTreeMap, BTreeSet};

/// Parser/extraction failures. Every failure maps to one fixed metadata status
/// and never yields partial extracted fields or classes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModuleInfoError {
    InvalidBudget,
    InvalidUtf8,
    InvalidSyntax,
    DuplicateKey,
    InvalidShape,
    InvalidUid,
    DuplicateClassUid,
    NonFiniteNumber,
    ByteLimit,
    DepthLimit,
    TokenLimit,
    StringLimit,
    NumericBound,
    ClassLimit,
    SubCategoryLimit,
}

impl ModuleInfoError {
    /// Fixed artifact metadata status for this failure.
    pub const fn status(self) -> MetadataStatus {
        match self {
            Self::ByteLimit
            | Self::DepthLimit
            | Self::TokenLimit
            | Self::StringLimit
            | Self::NumericBound
            | Self::ClassLimit
            | Self::SubCategoryLimit => MetadataStatus::Oversized,
            Self::InvalidBudget
            | Self::InvalidUtf8
            | Self::InvalidSyntax
            | Self::DuplicateKey
            | Self::InvalidShape
            | Self::InvalidUid
            | Self::DuplicateClassUid
            | Self::NonFiniteNumber => MetadataStatus::Malformed,
        }
    }
}

/// Parse one bounded UTF-8 sidecar document into allowlisted module metadata.
pub fn parse_moduleinfo(
    bytes: &[u8],
    location: ModuleInfoLocation,
    budgets: &InventoryBudgets,
) -> Result<ModuleInfo, ModuleInfoError> {
    if !budgets.validate() {
        return Err(ModuleInfoError::InvalidBudget);
    }
    if bytes.len() > budgets.max_moduleinfo_bytes {
        return Err(ModuleInfoError::ByteLimit);
    }
    let input = std::str::from_utf8(bytes).map_err(|_| ModuleInfoError::InvalidUtf8)?;
    let root = parse_json5(input, budgets)?;
    extract_moduleinfo(root, location, budgets)
}

/// Parsed JSON5 value used only inside this crate and its unit tests.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Json5Value {
    Null,
    Bool(bool),
    Number,
    String(String),
    Array(Vec<Self>),
    Object(BTreeMap<String, Self>),
}

/// Parse bounded JSON5 without evaluation.
pub(crate) fn parse_json5(
    input: &str,
    budgets: &InventoryBudgets,
) -> Result<Json5Value, ModuleInfoError> {
    if !budgets.validate() {
        return Err(ModuleInfoError::InvalidBudget);
    }
    if input.len() > budgets.max_moduleinfo_bytes {
        return Err(ModuleInfoError::ByteLimit);
    }
    let mut parser = Parser {
        chars: input.chars().collect(),
        position: 0,
        tokens: 0,
        budgets,
    };
    parser.skip_trivia()?;
    let value = parser.parse_value(0)?;
    parser.skip_trivia()?;
    if parser.position != parser.chars.len() {
        return Err(ModuleInfoError::InvalidSyntax);
    }
    Ok(value)
}

fn extract_moduleinfo(
    root: Json5Value,
    location: ModuleInfoLocation,
    budgets: &InventoryBudgets,
) -> Result<ModuleInfo, ModuleInfoError> {
    let Json5Value::Object(root) = root else {
        return Err(ModuleInfoError::InvalidShape);
    };
    let name = optional_display_text(&root, "Name", budgets)?;
    let version = optional_display_text(&root, "Version", budgets)?;
    let factory_vendor = match root.get("Factory Info") {
        None => None,
        Some(Json5Value::Object(factory)) => optional_display_text(factory, "Vendor", budgets)?,
        Some(_) => return Err(ModuleInfoError::InvalidShape),
    };
    let classes = match root.get("Classes") {
        None => Vec::new(),
        Some(Json5Value::Array(entries)) => {
            if entries.len() > budgets.max_declared_classes_per_module {
                return Err(ModuleInfoError::ClassLimit);
            }
            extract_classes(entries, budgets)?
        }
        Some(_) => return Err(ModuleInfoError::InvalidShape),
    };
    Ok(ModuleInfo {
        location,
        name,
        version,
        factory_vendor,
        classes,
    })
}

fn extract_classes(
    entries: &[Json5Value],
    budgets: &InventoryBudgets,
) -> Result<Vec<DeclaredClass>, ModuleInfoError> {
    let mut classes = Vec::new();
    let mut seen_cids = BTreeSet::new();
    for entry in entries {
        let Json5Value::Object(object) = entry else {
            return Err(ModuleInfoError::InvalidShape);
        };
        let category_raw = match object.get("Category") {
            Some(Json5Value::String(value)) => value.as_str(),
            _ => return Err(ModuleInfoError::InvalidShape),
        };
        if category_raw != "Audio Module Class" {
            continue;
        }
        let cid_raw = match object.get("CID") {
            Some(Json5Value::String(value)) => value.as_str(),
            _ => return Err(ModuleInfoError::InvalidShape),
        };
        let cid = CanonicalClassUid::parse(cid_raw).map_err(|_| ModuleInfoError::InvalidUid)?;
        if !seen_cids.insert(cid.clone()) {
            return Err(ModuleInfoError::DuplicateClassUid);
        }
        let name = optional_display_text(object, "Name", budgets)?;
        let vendor = optional_display_text(object, "Vendor", budgets)?;
        let version = optional_display_text(object, "Version", budgets)?;
        let sub_categories_raw = match object.get("Sub Categories") {
            None => Vec::new(),
            Some(Json5Value::Array(values)) => {
                if values.len() > budgets.max_sub_categories_per_class {
                    return Err(ModuleInfoError::SubCategoryLimit);
                }
                let mut raw = Vec::with_capacity(values.len());
                for value in values {
                    let Json5Value::String(text) = value else {
                        return Err(ModuleInfoError::InvalidShape);
                    };
                    if text.contains('\0') {
                        return Err(ModuleInfoError::InvalidShape);
                    }
                    raw.push(text.as_str());
                }
                raw
            }
            Some(_) => return Err(ModuleInfoError::InvalidShape),
        };
        let kind = derive_plugin_kind(sub_categories_raw.iter().copied());
        let sub_categories = sub_categories_raw
            .iter()
            .map(|value| {
                normalize_display_text_limited(
                    value,
                    budgets.max_display_text_bytes,
                    budgets.max_display_text_utf16,
                )
            })
            .collect();
        classes.push(DeclaredClass {
            cid,
            name,
            vendor,
            version,
            category: normalize_display_text_limited(
                category_raw,
                budgets.max_display_text_bytes,
                budgets.max_display_text_utf16,
            ),
            sub_categories,
            kind,
        });
    }
    Ok(classes)
}

fn optional_display_text(
    object: &BTreeMap<String, Json5Value>,
    key: &str,
    budgets: &InventoryBudgets,
) -> Result<Option<crate::normalize::BoundedText>, ModuleInfoError> {
    match object.get(key) {
        None => Ok(None),
        Some(Json5Value::String(value)) => {
            // Display text is stored device-locally and projected as bounded
            // text; escaped NUL is not admissible in either boundary.
            if value.contains('\0') {
                return Err(ModuleInfoError::InvalidShape);
            }
            Ok(Some(normalize_display_text_limited(
                value,
                budgets.max_display_text_bytes,
                budgets.max_display_text_utf16,
            )))
        }
        Some(_) => Err(ModuleInfoError::InvalidShape),
    }
}

struct Parser<'a> {
    chars: Vec<char>,
    position: usize,
    tokens: usize,
    budgets: &'a InventoryBudgets,
}

impl Parser<'_> {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.position).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.position + offset).copied()
    }

    fn next_char(&mut self) -> Option<char> {
        let character = self.peek()?;
        self.position += 1;
        Some(character)
    }

    fn bump_token(&mut self) -> Result<(), ModuleInfoError> {
        self.tokens = self.tokens.saturating_add(1);
        if self.tokens > self.budgets.json5_max_tokens {
            return Err(ModuleInfoError::TokenLimit);
        }
        Ok(())
    }

    fn skip_trivia(&mut self) -> Result<(), ModuleInfoError> {
        loop {
            while matches!(self.peek(), Some(character) if is_json5_whitespace(character)) {
                self.position += 1;
            }
            if self.peek() != Some('/') {
                return Ok(());
            }
            match self.peek_at(1) {
                Some('/') => {
                    self.position += 2;
                    while let Some(character) = self.next_char() {
                        if is_line_terminator(character) {
                            break;
                        }
                    }
                }
                Some('*') => {
                    self.position += 2;
                    let mut closed = false;
                    while let Some(character) = self.next_char() {
                        if character == '*' && self.peek() == Some('/') {
                            self.position += 1;
                            closed = true;
                            break;
                        }
                    }
                    if !closed {
                        return Err(ModuleInfoError::InvalidSyntax);
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    fn parse_value(&mut self, depth: usize) -> Result<Json5Value, ModuleInfoError> {
        self.skip_trivia()?;
        let character = self.peek().ok_or(ModuleInfoError::InvalidSyntax)?;
        match character {
            '{' => {
                if depth >= self.budgets.json5_max_depth {
                    return Err(ModuleInfoError::DepthLimit);
                }
                self.bump_token()?;
                self.position += 1;
                self.parse_object(depth + 1)
            }
            '[' => {
                if depth >= self.budgets.json5_max_depth {
                    return Err(ModuleInfoError::DepthLimit);
                }
                self.bump_token()?;
                self.position += 1;
                self.parse_array(depth + 1)
            }
            '"' | '\'' => Ok(Json5Value::String(self.parse_string()?)),
            't' => {
                self.bump_token()?;
                self.expect_keyword("true")?;
                Ok(Json5Value::Bool(true))
            }
            'f' => {
                self.bump_token()?;
                self.expect_keyword("false")?;
                Ok(Json5Value::Bool(false))
            }
            'n' => {
                self.bump_token()?;
                self.expect_keyword("null")?;
                Ok(Json5Value::Null)
            }
            'N' => {
                if self.has_keyword_at_position("NaN") {
                    Err(ModuleInfoError::NonFiniteNumber)
                } else {
                    Err(ModuleInfoError::InvalidSyntax)
                }
            }
            'I' => {
                if self.has_keyword_at_position("Infinity") {
                    Err(ModuleInfoError::NonFiniteNumber)
                } else {
                    Err(ModuleInfoError::InvalidSyntax)
                }
            }
            '+' | '-' | '.' | '0'..='9' => {
                let start = self.position;
                if character == '+' || character == '-' {
                    self.position += 1;
                    if self.has_keyword_at_position("Infinity")
                        || self.has_keyword_at_position("NaN")
                    {
                        return Err(ModuleInfoError::NonFiniteNumber);
                    }
                    self.position = start;
                }
                self.parse_number()?;
                Ok(Json5Value::Number)
            }
            _ => Err(ModuleInfoError::InvalidSyntax),
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<Json5Value, ModuleInfoError> {
        let mut values = BTreeMap::new();
        self.skip_trivia()?;
        if self.peek() == Some('}') {
            self.bump_token()?;
            self.position += 1;
            return Ok(Json5Value::Object(values));
        }
        loop {
            self.skip_trivia()?;
            let key = match self.peek() {
                Some('"') | Some('\'') => self.parse_string()?,
                _ if self.starts_identifier() => self.parse_identifier()?,
                _ => return Err(ModuleInfoError::InvalidSyntax),
            };
            self.skip_trivia()?;
            self.expect_char(':')?;
            let value = self.parse_value(depth)?;
            if values.insert(key, value).is_some() {
                return Err(ModuleInfoError::DuplicateKey);
            }
            self.skip_trivia()?;
            match self.peek() {
                Some('}') => {
                    self.bump_token()?;
                    self.position += 1;
                    return Ok(Json5Value::Object(values));
                }
                Some(',') => {
                    self.bump_token()?;
                    self.position += 1;
                    self.skip_trivia()?;
                    if self.peek() == Some('}') {
                        self.bump_token()?;
                        self.position += 1;
                        return Ok(Json5Value::Object(values));
                    }
                }
                _ => return Err(ModuleInfoError::InvalidSyntax),
            }
        }
    }

    fn parse_array(&mut self, depth: usize) -> Result<Json5Value, ModuleInfoError> {
        let mut values = Vec::new();
        self.skip_trivia()?;
        if self.peek() == Some(']') {
            self.bump_token()?;
            self.position += 1;
            return Ok(Json5Value::Array(values));
        }
        loop {
            let value = self.parse_value(depth)?;
            values.push(value);
            self.skip_trivia()?;
            match self.peek() {
                Some(']') => {
                    self.bump_token()?;
                    self.position += 1;
                    return Ok(Json5Value::Array(values));
                }
                Some(',') => {
                    self.bump_token()?;
                    self.position += 1;
                    self.skip_trivia()?;
                    if self.peek() == Some(']') {
                        self.bump_token()?;
                        self.position += 1;
                        return Ok(Json5Value::Array(values));
                    }
                }
                _ => return Err(ModuleInfoError::InvalidSyntax),
            }
        }
    }

    fn expect_char(&mut self, expected: char) -> Result<(), ModuleInfoError> {
        if self.peek() != Some(expected) {
            return Err(ModuleInfoError::InvalidSyntax);
        }
        self.bump_token()?;
        self.position += 1;
        Ok(())
    }

    fn expect_keyword(&mut self, keyword: &str) -> Result<(), ModuleInfoError> {
        if !self.has_keyword_at_position(keyword) {
            return Err(ModuleInfoError::InvalidSyntax);
        }
        self.position += keyword.len();
        Ok(())
    }

    fn has_keyword_at_position(&self, keyword: &str) -> bool {
        let mut index = self.position;
        for expected in keyword.chars() {
            if self.chars.get(index).copied() != Some(expected) {
                return false;
            }
            index += 1;
        }
        match self.chars.get(index).copied() {
            None => true,
            Some(next) => !is_identifier_continue(next) && next != '.' && next != '\\',
        }
    }

    fn starts_identifier(&self) -> bool {
        match self.peek() {
            Some(character) if is_identifier_start(character) => true,
            Some('\\') => self.peek_at(1) == Some('u'),
            _ => false,
        }
    }

    fn parse_identifier(&mut self) -> Result<String, ModuleInfoError> {
        self.bump_token()?;
        let mut output = String::new();
        let mut first = true;
        loop {
            match self.peek() {
                Some('\\') => {
                    self.position += 1;
                    if self.peek() != Some('u') {
                        return Err(ModuleInfoError::InvalidSyntax);
                    }
                    self.position += 1;
                    let character = self.parse_unicode_escape_after_u()?;
                    if first {
                        if !is_identifier_start(character) {
                            return Err(ModuleInfoError::InvalidSyntax);
                        }
                        first = false;
                    } else if !is_identifier_continue(character) {
                        return Err(ModuleInfoError::InvalidSyntax);
                    }
                    self.push_bounded_char(&mut output, character)?;
                }
                Some(character)
                    if (first && is_identifier_start(character))
                        || (!first && is_identifier_continue(character)) =>
                {
                    self.position += 1;
                    self.push_bounded_char(&mut output, character)?;
                    first = false;
                }
                _ => break,
            }
        }
        if output.is_empty() {
            return Err(ModuleInfoError::InvalidSyntax);
        }
        Ok(output)
    }

    fn parse_string(&mut self) -> Result<String, ModuleInfoError> {
        let quote = self.peek().ok_or(ModuleInfoError::InvalidSyntax)?;
        self.bump_token()?;
        self.position += 1;
        let mut output = String::new();
        loop {
            let character = self.next_char().ok_or(ModuleInfoError::InvalidSyntax)?;
            if character == quote {
                return Ok(output);
            }
            if character == '\\' {
                self.parse_string_escape(&mut output)?;
            } else if is_line_terminator(character)
                || character == '\0'
                || (character.is_control() && character != '\t')
            {
                return Err(ModuleInfoError::InvalidSyntax);
            } else {
                self.push_bounded_char(&mut output, character)?;
            }
        }
    }

    fn parse_string_escape(&mut self, output: &mut String) -> Result<(), ModuleInfoError> {
        let escaped = self.next_char().ok_or(ModuleInfoError::InvalidSyntax)?;
        match escaped {
            '\'' => self.push_bounded_char(output, '\'')?,
            '"' => self.push_bounded_char(output, '"')?,
            '\\' => self.push_bounded_char(output, '\\')?,
            '/' => self.push_bounded_char(output, '/')?,
            'b' => self.push_bounded_char(output, '\u{0008}')?,
            'f' => self.push_bounded_char(output, '\u{000c}')?,
            'n' => self.push_bounded_char(output, '\n')?,
            'r' => self.push_bounded_char(output, '\r')?,
            't' => self.push_bounded_char(output, '\t')?,
            'v' => self.push_bounded_char(output, '\u{000b}')?,
            '0' => {
                if matches!(self.peek(), Some(next) if next.is_ascii_digit()) {
                    return Err(ModuleInfoError::InvalidSyntax);
                }
                self.push_bounded_char(output, '\0')?;
            }
            'x' => {
                let value = self.read_hex_digits(2)?;
                let character = char::from_u32(value).ok_or(ModuleInfoError::InvalidSyntax)?;
                self.push_bounded_char(output, character)?;
            }
            'u' => {
                let character = self.parse_unicode_escape_after_u()?;
                self.push_bounded_char(output, character)?;
            }
            '\n' => {}
            '\r' => {
                if self.peek() == Some('\n') {
                    self.position += 1;
                }
            }
            '\u{2028}' | '\u{2029}' => {}
            _ => return Err(ModuleInfoError::InvalidSyntax),
        }
        Ok(())
    }

    fn push_bounded_char(
        &self,
        output: &mut String,
        character: char,
    ) -> Result<(), ModuleInfoError> {
        if output.len() + character.len_utf8() > self.budgets.json5_max_string_bytes {
            return Err(ModuleInfoError::StringLimit);
        }
        output.push(character);
        Ok(())
    }

    fn read_hex_digits(&mut self, count: usize) -> Result<u32, ModuleInfoError> {
        let mut value = 0u32;
        for _ in 0..count {
            let character = self.next_char().ok_or(ModuleInfoError::InvalidSyntax)?;
            let digit = character
                .to_digit(16)
                .ok_or(ModuleInfoError::InvalidSyntax)?;
            value = value
                .checked_mul(16)
                .and_then(|current| current.checked_add(digit))
                .ok_or(ModuleInfoError::InvalidSyntax)?;
        }
        Ok(value)
    }

    fn parse_unicode_escape_after_u(&mut self) -> Result<char, ModuleInfoError> {
        if self.peek() == Some('{') {
            self.position += 1;
            let mut value = 0u32;
            let mut digits = 0usize;
            loop {
                match self.peek() {
                    Some('}') => {
                        self.position += 1;
                        break;
                    }
                    Some(character) => {
                        let digit = character
                            .to_digit(16)
                            .ok_or(ModuleInfoError::InvalidSyntax)?;
                        self.position += 1;
                        digits += 1;
                        if digits > 6 {
                            return Err(ModuleInfoError::InvalidSyntax);
                        }
                        value = value
                            .checked_mul(16)
                            .and_then(|current| current.checked_add(digit))
                            .ok_or(ModuleInfoError::InvalidSyntax)?;
                    }
                    None => return Err(ModuleInfoError::InvalidSyntax),
                }
            }
            if digits == 0 || value > 0x10ffff || (0xd800..=0xdfff).contains(&value) {
                return Err(ModuleInfoError::InvalidSyntax);
            }
            return char::from_u32(value).ok_or(ModuleInfoError::InvalidSyntax);
        }
        let first = self.read_hex_digits(4)?;
        if (0xd800..=0xdbff).contains(&first) {
            if self.peek() != Some('\\') || self.peek_at(1) != Some('u') {
                return Err(ModuleInfoError::InvalidSyntax);
            }
            self.position += 2;
            let second = self.read_hex_digits(4)?;
            if !(0xdc00..=0xdfff).contains(&second) {
                return Err(ModuleInfoError::InvalidSyntax);
            }
            let combined = 0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00);
            char::from_u32(combined).ok_or(ModuleInfoError::InvalidSyntax)
        } else if (0xdc00..=0xdfff).contains(&first) {
            Err(ModuleInfoError::InvalidSyntax)
        } else {
            char::from_u32(first).ok_or(ModuleInfoError::InvalidSyntax)
        }
    }

    fn parse_number(&mut self) -> Result<(), ModuleInfoError> {
        self.bump_token()?;
        let start = self.position;
        if matches!(self.peek(), Some('+' | '-')) {
            self.position += 1;
        }
        let is_hex = self.peek() == Some('0') && matches!(self.peek_at(1), Some('x' | 'X'));
        if is_hex {
            self.position += 2;
            let mut digits = 0usize;
            while matches!(self.peek(), Some(character) if character.is_ascii_hexdigit()) {
                self.position += 1;
                digits += 1;
                self.check_number_length(start)?;
            }
            if digits == 0 {
                return Err(ModuleInfoError::InvalidSyntax);
            }
        } else {
            if self.peek() == Some('.') {
                self.position += 1;
                let mut digits = 0usize;
                while matches!(self.peek(), Some(character) if character.is_ascii_digit()) {
                    self.position += 1;
                    digits += 1;
                    self.check_number_length(start)?;
                }
                if digits == 0 {
                    return Err(ModuleInfoError::InvalidSyntax);
                }
            } else {
                match self.peek() {
                    Some('0') => {
                        self.position += 1;
                        if matches!(self.peek(), Some(character) if character.is_ascii_digit()) {
                            return Err(ModuleInfoError::InvalidSyntax);
                        }
                    }
                    Some(character) if character.is_ascii_digit() => {
                        while matches!(self.peek(), Some(next) if next.is_ascii_digit()) {
                            self.position += 1;
                            self.check_number_length(start)?;
                        }
                    }
                    _ => return Err(ModuleInfoError::InvalidSyntax),
                }
                if self.peek() == Some('.') {
                    self.position += 1;
                    self.check_number_length(start)?;
                    while matches!(self.peek(), Some(character) if character.is_ascii_digit()) {
                        self.position += 1;
                        self.check_number_length(start)?;
                    }
                }
            }
            if matches!(self.peek(), Some('e' | 'E')) {
                self.position += 1;
                self.check_number_length(start)?;
                if matches!(self.peek(), Some('+' | '-')) {
                    self.position += 1;
                    self.check_number_length(start)?;
                }
                let mut digits = 0usize;
                let mut exponent = 0u32;
                while let Some(character) = self.peek() {
                    let Some(digit) = character.to_digit(10) else {
                        break;
                    };
                    self.position += 1;
                    self.check_number_length(start)?;
                    digits += 1;
                    exponent = exponent.saturating_mul(10).saturating_add(digit);
                    if exponent > self.budgets.json5_max_exponent {
                        return Err(ModuleInfoError::NumericBound);
                    }
                }
                if digits == 0 {
                    return Err(ModuleInfoError::InvalidSyntax);
                }
            }
        }
        self.check_number_length(start)?;
        if let Some(next) = self.peek()
            && (is_identifier_continue(next) || next == '.' || next == '\\')
        {
            return Err(ModuleInfoError::InvalidSyntax);
        }
        Ok(())
    }

    fn check_number_length(&self, start: usize) -> Result<(), ModuleInfoError> {
        if self.position - start > self.budgets.json5_max_number_chars {
            return Err(ModuleInfoError::NumericBound);
        }
        Ok(())
    }
}

fn is_json5_whitespace(character: char) -> bool {
    matches!(
        character,
        '\u{0009}'..='\u{000d}'
            | '\u{0020}'
            | '\u{00a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2028}'..='\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    )
}

fn is_line_terminator(character: char) -> bool {
    matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

fn is_identifier_start(character: char) -> bool {
    character == '$' || character == '_' || character.is_alphabetic()
}

fn is_identifier_continue(character: char) -> bool {
    is_identifier_start(character)
        || character.is_numeric()
        || matches!(character, '\u{200c}' | '\u{200d}')
}

#[cfg(test)]
mod tests {
    use super::{ModuleInfoError, ModuleInfoLocation, parse_moduleinfo};
    use crate::budgets::InventoryBudgets;

    #[test]
    fn accepts_json5_whitespace() {
        let whitespace = [
            '\u{0009}', '\u{000a}', '\u{000b}', '\u{000c}', '\u{000d}', '\u{0020}', '\u{00a0}',
            '\u{1680}', '\u{2000}', '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}',
            '\u{2006}', '\u{2007}', '\u{2008}', '\u{2009}', '\u{200a}', '\u{2028}', '\u{2029}',
            '\u{202f}', '\u{205f}', '\u{3000}', '\u{feff}',
        ];
        for character in whitespace {
            let input = format!("{character}{{Name: 'Plugin', Classes: []}}");
            assert!(
                parse_moduleinfo(
                    input.as_bytes(),
                    ModuleInfoLocation::Resources,
                    &InventoryBudgets::default(),
                )
                .is_ok(),
                "U+{:04X}",
                character as u32,
            );
        }
    }

    #[test]
    fn rejects_non_json5_unicode_whitespace() {
        let input = "\u{0085}{Name: 'Plugin', Classes: []}";
        assert_eq!(
            parse_moduleinfo(
                input.as_bytes(),
                ModuleInfoLocation::Resources,
                &InventoryBudgets::default(),
            ),
            Err(ModuleInfoError::InvalidSyntax)
        );
    }
}
