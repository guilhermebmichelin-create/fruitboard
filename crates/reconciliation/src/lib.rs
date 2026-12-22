//! Filesystem-metadata reconciliation for one root, without I/O or persistence.
//!
//! Inputs are boundary-normalized relative paths and qualified local identities.
//! A completed enumeration is necessary but not sufficient for production apply:
//! storage must also fence generation, revision, lease and cancellation atomically.
//! This bounded reference core is consumed by `fruitboard-scan-execution` as
//! advisory change summaries; authoritative publication remains fenced by
//! storage.
use std::collections::{BTreeMap, BTreeSet};

/// Qualified physical identity, never a logical project identifier.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Identity {
    pub volume: u64,
    pub file: u128,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Metadata {
    pub size: u64,
    pub modified_ns: i128,
    pub identity: Option<Identity>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Location {
    pub path: String,
    pub metadata: Metadata,
    pub present: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    pub path: String,
    pub metadata: Metadata,
}

/// End-of-traversal outcome; early EOF without Complete is never authoritative.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Complete,
    Partial,
    Cancelled,
    Offline,
    Denied,
    ResourceLimit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rejected {
    Incomplete(Outcome),
    DuplicatePath,
    InvalidPath,
    ResourceLimit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Added(String),
    Modified(String),
    Replaced(String),
    /// The path remains observable, but physical continuity is uncertain
    /// because identity availability changed between observations.
    IdentityUncertain {
        path: String,
        was_available: bool,
        is_available: bool,
    },
    Missing(String),
    Restored(String),
    /// Unambiguous same-run physical continuity evidence; histories stay per path.
    RenameEvidence {
        from: String,
        to: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// Deterministic normalized-path order, including retained missing locations.
    pub locations: Vec<Location>,
    pub changes: Vec<Change>,
}

// A small reference slice, not the eventual streaming/staging implementation.
const MAX_RECORDS: usize = 10_000;
const MAX_PATH_BYTES: usize = 32_768;
const MAX_TOTAL_PATH_BYTES: usize = 4 * 1024 * 1024;

fn validate_path(path: &str, bytes: &mut usize) -> Result<(), Rejected> {
    // Boundary owns Windows canonicalization/case semantics. Reject obvious
    // non-relative or non-normalized input here without echoing it in errors.
    // In particular, reject shapes Windows would silently rewrite (a trailing
    // period or space on any component aliases `a.flp.` to `a.flp` and `.. `
    // to a parent traversal), reserved device names, and control characters.
    if path.is_empty()
        || path.starts_with(['/', '\\'])
        || path.contains(':')
        || path.chars().any(char::is_control)
        || path.split(['/', '\\']).any(|part| {
            matches!(part, "" | "." | "..")
                || part.ends_with('.')
                || part.ends_with(' ')
                || is_reserved_device_component(part)
        })
    {
        return Err(Rejected::InvalidPath);
    }
    *bytes = bytes.saturating_add(path.len());
    if path.len() > MAX_PATH_BYTES || *bytes > MAX_TOTAL_PATH_BYTES {
        return Err(Rejected::ResourceLimit);
    }
    Ok(())
}

/// Windows reserved device names, matched ASCII-case-insensitively on the
/// stem before the first period, so `aux.flp` is reserved but `console` and
/// `com10` are ordinary names. The alias forms Win32 also maps to devices
/// count as reserved: the `CONIN$`/`CONOUT$` console devices, `COM0`/`LPT0`,
/// the superscript digit forms (such as `COM¹`), and a stem carrying
/// trailing spaces before the extension dot (`NUL .flp`), which Windows
/// strips before the device check.
fn is_reserved_device_component(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or(part).trim_end_matches(' ');
    if ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"]
        .iter()
        .any(|reserved| stem.eq_ignore_ascii_case(reserved))
    {
        return true;
    }
    // COM0–COM9 / LPT0–LPT9: the digit must end the stem, so `com10` and
    // `com1a` stay ordinary names.
    let mut chars = stem.chars();
    let (first, second, third, fourth, fifth) = (
        chars.next(),
        chars.next(),
        chars.next(),
        chars.next(),
        chars.next(),
    );
    let is_com = first.is_some_and(|c| c.eq_ignore_ascii_case(&'c'))
        && second.is_some_and(|c| c.eq_ignore_ascii_case(&'o'))
        && third.is_some_and(|c| c.eq_ignore_ascii_case(&'m'));
    let is_lpt = first.is_some_and(|c| c.eq_ignore_ascii_case(&'l'))
        && second.is_some_and(|c| c.eq_ignore_ascii_case(&'p'))
        && third.is_some_and(|c| c.eq_ignore_ascii_case(&'t'));
    fifth.is_none()
        && (is_com || is_lpt)
        && matches!(fourth, Some('0'..='9' | '\u{b9}' | '\u{b2}' | '\u{b3}'))
}

/// Produces an all-or-nothing proposal. No file bytes are read or modified.
/// Callers must not publish this proposal without the durable apply contract.
pub fn reconcile(
    previous: &[Location],
    observed: &[Observation],
    outcome: Outcome,
) -> Result<Plan, Rejected> {
    if outcome != Outcome::Complete {
        return Err(Rejected::Incomplete(outcome));
    }
    if previous.len().saturating_add(observed.len()) > MAX_RECORDS {
        return Err(Rejected::ResourceLimit);
    }
    let mut bytes = 0;
    let mut old = BTreeMap::new();
    for location in previous {
        validate_path(&location.path, &mut bytes)?;
        if old.insert(location.path.clone(), location).is_some() {
            return Err(Rejected::DuplicatePath);
        }
    }
    let mut seen = BTreeMap::new();
    for observation in observed {
        validate_path(&observation.path, &mut bytes)?;
        if seen.insert(observation.path.clone(), observation).is_some() {
            return Err(Rejected::DuplicatePath);
        }
    }
    let paths: BTreeSet<_> = old.keys().chain(seen.keys()).cloned().collect();
    let mut locations = Vec::new();
    let mut changes = Vec::new();
    for path in paths {
        match (old.get(&path), seen.get(&path)) {
            (Some(before), Some(after)) => {
                if !before.present {
                    changes.push(Change::Restored(path.clone()));
                }
                let was_identity_available = before.metadata.identity.is_some();
                let is_identity_available = after.metadata.identity.is_some();
                if was_identity_available != is_identity_available {
                    changes.push(Change::IdentityUncertain {
                        path: path.clone(),
                        was_available: was_identity_available,
                        is_available: is_identity_available,
                    });
                }
                let file_metadata_changed = before.metadata.size != after.metadata.size
                    || before.metadata.modified_ns != after.metadata.modified_ns;
                match (&before.metadata.identity, &after.metadata.identity) {
                    (Some(a), Some(b)) if a != b => changes.push(Change::Replaced(path.clone())),
                    _ if file_metadata_changed => changes.push(Change::Modified(path.clone())),
                    _ => {}
                }
                locations.push(Location {
                    path,
                    metadata: after.metadata.clone(),
                    present: true,
                });
            }
            (None, Some(after)) => {
                changes.push(Change::Added(path.clone()));
                locations.push(Location {
                    path,
                    metadata: after.metadata.clone(),
                    present: true,
                });
            }
            (Some(before), None) => {
                if before.present {
                    changes.push(Change::Missing(path.clone()));
                }
                let mut retained = (*before).clone();
                retained.present = false;
                locations.push(retained);
            }
            (None, None) => unreachable!("union contains only known paths"),
        }
    }
    // Count ALL live aliases, not just added/removed candidates. A surviving
    // alias makes a one-removed/one-added pair ambiguous, not a proven rename.
    let mut old_ids: BTreeMap<&Identity, Vec<&str>> = BTreeMap::new();
    let mut new_ids: BTreeMap<&Identity, Vec<&str>> = BTreeMap::new();
    for location in previous.iter().filter(|location| location.present) {
        if let Some(id) = &location.metadata.identity {
            old_ids.entry(id).or_default().push(&location.path);
        }
    }
    for observation in observed {
        if let Some(id) = &observation.metadata.identity {
            new_ids.entry(id).or_default().push(&observation.path);
        }
    }
    for (id, from) in old_ids {
        if let Some(to) = new_ids.get(id)
            && from.len() == 1
            && to.len() == 1
            && from[0] != to[0]
            && !seen.contains_key(from[0])
            && !old.contains_key(to[0])
        {
            changes.push(Change::RenameEvidence {
                from: from[0].into(),
                to: to[0].into(),
            });
        }
    }
    Ok(Plan { locations, changes })
}

#[cfg(test)]
mod tests;
