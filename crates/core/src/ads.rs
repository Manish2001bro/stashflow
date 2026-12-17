//! Ad configuration model. The single source of truth is `ui/ads.config.json`.
//! Core code never talks to an ad network; the UI (`ui/ads.js`) renders slots from this config,
//! so the owner can plug in any ad network later by editing JSON only.
use serde::Deserialize;
use std::collections::BTreeMap;

pub const BUNDLED: &str = include_str!("../../../ui/ads.config.json");
pub const KNOWN_PROVIDERS: &[&str] = &["none", "house", "custom_html", "adsense"];

#[derive(Debug, Clone, Deserialize)]
pub struct Slot {
    pub enabled: bool,
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub unit_id: String,
    #[serde(default)]
    pub every_n_actions: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AdsConfig {
    pub enabled: bool,
    pub provider: String,
    #[serde(default)]
    pub slots: BTreeMap<String, Slot>,
}

pub fn parse(s: &str) -> Result<AdsConfig, String> {
    let c: AdsConfig = serde_json::from_str(s).map_err(|e| format!("ads.config.json: {e}"))?;
    if !KNOWN_PROVIDERS.contains(&c.provider.as_str()) {
        return Err(format!("unknown ad provider `{}`", c.provider));
    }
    for (name, slot) in &c.slots {
        if !slot.provider.is_empty() && !KNOWN_PROVIDERS.contains(&slot.provider.as_str()) {
            return Err(format!("slot `{name}`: unknown provider `{}`", slot.provider));
        }
    }
    Ok(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_config_is_valid_and_ships_disabled() {
        let c = parse(BUNDLED).expect("bundled ads config must parse");
        assert!(!c.enabled, "ads must ship disabled until the owner configures a network");
        assert!(c.slots.contains_key("banner_bottom"));
    }

    #[test]
    fn unknown_provider_is_rejected() {
        let bad = r#"{"enabled":true,"provider":"nope","slots":{}}"#;
        assert!(parse(bad).is_err());
    }

    #[test]
    fn slot_provider_override_is_validated() {
        let bad = r#"{"enabled":true,"provider":"house","slots":{"a":{"enabled":true,"provider":"zzz"}}}"#;
        assert!(parse(bad).is_err());
    }
}
