//! Versioned era-profile promotion capability (`era-profile-promotion-v1`).
//!
//! Promotion is an explicit capability advertised by the parser descriptor
//! and echoed by replies for exact admitted builds. It is never selected by an
//! environment variable, and an exact build never inherits another profile,
//! era or neighboring build. Profile versions are immutable registrations.

use serde_json::{Value, json};

pub const CONTRACT_VERSION: &str = "era-profile-promotion-v1";
pub const FL21_PROFILE_ID: &str = "FL21";
pub const FL21_PROFILE_VERSION: u64 = 1;
pub const FL21_BUILD: &str = "21.2.2.3914";

/// Slice-6 qualified fields for the FL21 profile version 1.
pub const FL21_FIELDS: [&str; 5] = [
    "savedVersion",
    "baseTempoBpm",
    "channelCount",
    "channelNames",
    "sampleReferences",
];

const FL21_BUILDS: [&str; 1] = [FL21_BUILD];

/// One immutable, explicitly registered promotion row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PromotedProfile {
    id: &'static str,
    version: u64,
    era: &'static str,
    builds: &'static [&'static str],
    fields: &'static [&'static str],
}

impl PromotedProfile {
    pub fn id(self) -> &'static str {
        self.id
    }

    pub fn version(self) -> u64 {
        self.version
    }

    pub fn era(self) -> &'static str {
        self.era
    }

    pub fn builds(self) -> &'static [&'static str] {
        self.builds
    }

    pub fn fields(self) -> &'static [&'static str] {
        self.fields
    }

    pub fn contract(self) -> &'static str {
        CONTRACT_VERSION
    }

    /// The canonical registry entry for this value (static provenance).
    pub fn canonical(self) -> &'static PromotedProfile {
        profiles()
            .iter()
            .find(|profile| **profile == self)
            .expect("promoted profile is registered")
    }

    pub fn admits(self, build: &str) -> bool {
        self.builds.contains(&build)
    }

    pub fn admitted_build(self, build: &str) -> Option<&'static str> {
        self.builds
            .iter()
            .copied()
            .find(|admitted| *admitted == build)
    }

    pub fn descriptor_json(self) -> Value {
        json!({
            "id": self.id,
            "version": self.version,
            "era": self.era,
            "builds": self.builds,
            "fields": self.fields,
        })
    }

    pub fn marker_json(self, build: &str) -> Option<Value> {
        let build = self.admitted_build(build)?;
        Some(json!({
            "contract": CONTRACT_VERSION,
            "id": self.id,
            "version": self.version,
            "build": build,
        }))
    }
}

pub const FL21_V1: PromotedProfile = PromotedProfile {
    id: FL21_PROFILE_ID,
    version: FL21_PROFILE_VERSION,
    era: "FL21_TO_23",
    builds: &FL21_BUILDS,
    fields: &FL21_FIELDS,
};

pub const PROFILES: [PromotedProfile; 1] = [FL21_V1];

pub fn profiles() -> &'static [PromotedProfile] {
    &PROFILES
}

pub fn profiles_json() -> Value {
    Value::Array(
        profiles()
            .iter()
            .map(|profile| profile.descriptor_json())
            .collect(),
    )
}

pub fn profile_for_build(build: &str) -> Option<PromotedProfile> {
    profiles()
        .iter()
        .copied()
        .find(|profile| profile.admits(build))
}

pub fn profile(id: &str, version: u64, build: &str) -> Option<PromotedProfile> {
    profiles()
        .iter()
        .copied()
        .find(|profile| profile.id == id && profile.version == version && profile.admits(build))
}

/// Validate and parse the optional promotion capability from a descriptor.
/// Both keys must be absent for an older/promotion-unaware descriptor; when
/// present every registered profile must match this binary's immutable
/// registry exactly, so spoofed ids, versions, builds, eras or field scopes
/// fail closed at the native boundary.
pub(super) fn parse_descriptor_capability(descriptor: &Value) -> Result<Vec<PromotedProfile>, ()> {
    let descriptor = descriptor.as_object().ok_or(())?;
    let contract = descriptor.get("promotionContract");
    let listed = descriptor.get("promotedProfiles");
    if contract.is_none() && listed.is_none() {
        return Ok(Vec::new());
    }
    if contract.and_then(Value::as_str) != Some(CONTRACT_VERSION) {
        return Err(());
    }
    let entries = listed.and_then(Value::as_array).ok_or(())?;
    if entries.len() > 8 {
        return Err(());
    }
    let mut result = Vec::with_capacity(entries.len());
    for entry in entries {
        let object = entry.as_object().ok_or(())?;
        if object.len() != 5
            || !object.contains_key("id")
            || !object.contains_key("version")
            || !object.contains_key("era")
            || !object.contains_key("builds")
            || !object.contains_key("fields")
        {
            return Err(());
        }
        let id = entry["id"].as_str().ok_or(())?;
        let version = entry["version"].as_u64().ok_or(())?;
        let era = entry["era"].as_str().ok_or(())?;
        let builds = entry["builds"]
            .as_array()
            .ok_or(())?
            .iter()
            .map(|build| build.as_str().ok_or(()))
            .collect::<Result<Vec<_>, _>>()?;
        let fields = entry["fields"]
            .as_array()
            .ok_or(())?
            .iter()
            .map(|field| field.as_str().ok_or(()))
            .collect::<Result<Vec<_>, _>>()?;
        let canonical = profiles()
            .iter()
            .copied()
            .find(|profile| {
                profile.id == id
                    && profile.version == version
                    && profile.era == era
                    && profile.builds == builds.as_slice()
                    && profile.fields == fields.as_slice()
            })
            .ok_or(())?;
        if result.contains(&canonical) {
            return Err(());
        }
        result.push(canonical);
    }
    Ok(result)
}

/// Parse an exact reply marker. The caller has already resolved the saved
/// version; the marker must name the same registered contract, profile and
/// admitted exact build.
pub(super) fn parse_reply_marker(
    marker: &Value,
    saved_version: &str,
) -> Result<PromotedProfile, ()> {
    let object = marker.as_object().ok_or(())?;
    if object.len() != 4
        || marker["contract"] != CONTRACT_VERSION
        || marker["build"] != saved_version
    {
        return Err(());
    }
    let id = marker["id"].as_str().ok_or(())?;
    let version = marker["version"].as_u64().ok_or(())?;
    let profile = profile(id, version, saved_version).ok_or(())?;
    if profile.admitted_build(saved_version) != Some(saved_version) {
        return Err(());
    }
    Ok(profile)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fl21_v1_registers_only_the_approved_exact_build() {
        assert_eq!(FL21_V1.id(), "FL21");
        assert_eq!(FL21_V1.version(), 1);
        assert_eq!(FL21_V1.era(), "FL21_TO_23");
        assert_eq!(FL21_V1.builds(), ["21.2.2.3914"]);
        assert_eq!(
            FL21_V1.fields(),
            [
                "savedVersion",
                "baseTempoBpm",
                "channelCount",
                "channelNames",
                "sampleReferences"
            ]
        );
        assert!(profile_for_build("21.2.2.3914").is_some());
        for other in ["21.2.3.4004", "24.1.0.4225", "20.0.1.451", "22.0.0.0"] {
            assert!(profile_for_build(other).is_none(), "{other}");
        }
    }

    #[test]
    fn descriptor_capability_rejects_spoofed_or_partial_claims() {
        let valid = json!({
            "promotionContract": CONTRACT_VERSION,
            "promotedProfiles": profiles_json()
        });
        assert_eq!(parse_descriptor_capability(&valid).unwrap(), vec![FL21_V1]);
        assert_eq!(
            parse_descriptor_capability(&json!({})).unwrap(),
            Vec::<PromotedProfile>::new()
        );
        assert_eq!(
            parse_descriptor_capability(&json!({
                "promotionContract": CONTRACT_VERSION,
                "promotedProfiles": []
            }))
            .unwrap(),
            Vec::<PromotedProfile>::new()
        );
        for bad in [
            json!({"promotionContract": CONTRACT_VERSION}),
            json!({"promotedProfiles": profiles_json()}),
            json!({"promotionContract": "era-profile-promotion-v2", "promotedProfiles": profiles_json()}),
            json!({"promotionContract": CONTRACT_VERSION, "promotedProfiles": [{"id":"FL21","version":2,"era":"FL21_TO_23","builds":["21.2.2.3914"],"fields":FL21_FIELDS}]}),
        ] {
            assert!(parse_descriptor_capability(&bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn descriptor_capability_rejects_non_object_descriptors_but_accepts_plain_objects() {
        for bad in [
            json!(null),
            json!([]),
            json!("promotion"),
            json!(1),
            json!(true),
        ] {
            assert!(
                parse_descriptor_capability(&bad).is_err(),
                "non-object descriptor must fail closed: {bad}"
            );
        }
        assert_eq!(
            parse_descriptor_capability(&json!({
                "adapter": "rust-parser",
                "protocolVersion": 1
            }))
            .unwrap(),
            Vec::<PromotedProfile>::new(),
            "a legitimate older descriptor object remains promotion-unaware"
        );
    }

    #[test]
    fn reply_marker_must_match_registered_build_and_version() {
        let marker = FL21_V1.marker_json("21.2.2.3914").unwrap();
        assert_eq!(parse_reply_marker(&marker, "21.2.2.3914").unwrap(), FL21_V1);
        assert!(parse_reply_marker(&marker, "21.2.3.4004").is_err());
        for pointer in ["/contract", "/id", "/version", "/build"] {
            let mut bad = marker.clone();
            *bad.pointer_mut(pointer).unwrap() = json!("spoofed");
            assert!(
                parse_reply_marker(&bad, "21.2.2.3914").is_err(),
                "{pointer}"
            );
        }
    }
}
