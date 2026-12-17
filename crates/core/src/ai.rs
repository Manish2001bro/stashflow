//! Bring-your-own-key AI. The end user pastes THEIR OWN free API key; we never see it,
//! never proxy it, and never pay for it. Speaks the OpenAI-compatible chat API that Google
//! AI Studio (Gemini), Groq and OpenRouter all offer.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

#[derive(Debug, Clone, Serialize)]
pub struct Preset {
    pub id: &'static str,
    pub label: &'static str,
    pub base_url: &'static str,
    pub default_model: &'static str,
    pub key_url: &'static str,
    pub steps: &'static str,
}

pub fn presets() -> Vec<Preset> {
    vec![
        Preset {
            id: "gemini",
            label: "Google Gemini (free)",
            base_url: "https://generativelanguage.googleapis.com/v1beta/openai",
            default_model: "gemini-2.5-flash",
            key_url: "https://aistudio.google.com/apikey",
            steps: "Sign in with a Google account, click \"Create API key\", copy it, paste it below.",
        },
        Preset {
            id: "groq",
            label: "Groq (free, very fast)",
            base_url: "https://api.groq.com/openai/v1",
            default_model: "llama-3.3-70b-versatile",
            key_url: "https://console.groq.com/keys",
            steps: "Create a free account, click \"Create API Key\", copy it, paste it below.",
        },
        Preset {
            id: "openrouter",
            label: "OpenRouter (free models)",
            base_url: "https://openrouter.ai/api/v1",
            default_model: "meta-llama/llama-3.3-70b-instruct:free",
            key_url: "https://openrouter.ai/keys",
            steps: "Create a free account, create a key, copy it, paste it below. Choose a model ending in \":free\".",
        },
        Preset {
            id: "custom",
            label: "Other OpenAI-compatible (advanced)",
            base_url: "",
            default_model: "",
            key_url: "",
            steps: "Enter the base URL, model and key of any OpenAI-compatible service (including local Ollama).",
        },
    ]
}

pub fn preset(id: &str) -> Option<Preset> {
    presets().into_iter().find(|p| p.id == id)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AiSettings {
    #[serde(default)]
    pub preset: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub base_url: String,
}

impl AiSettings {
    pub fn configured(&self) -> bool {
        !self.preset.is_empty() && !self.model.trim().is_empty() && !self.effective_base().is_empty()
    }
    pub fn effective_base(&self) -> String {
        if self.preset == "custom" || self.preset.is_empty() {
            self.base_url.trim_end_matches('/').to_string()
        } else {
            preset(&self.preset).map(|p| p.base_url.to_string()).unwrap_or_default()
        }
    }
}

pub fn request_body(model: &str, system: &str, user: &str) -> Value {
    json!({
        "model": model,
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": user}
        ],
        "temperature": 0.3
    })
}

pub fn parse_response(v: &Value) -> Result<String, String> {
    v["choices"][0]["message"]["content"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "The AI service returned an empty answer. Try again.".to_string())
}

pub fn friendly_error(status: u16) -> String {
    match status {
        400 => "The AI service rejected the request. The model name may be wrong: open AI setup and pick a model from the list.".into(),
        401 | 403 => "Your API key was rejected. Open AI setup and paste the key again (make sure there are no spaces).".into(),
        404 => "Model or address not found. Open AI setup and choose a model from the list.".into(),
        429 => "You reached the free limit of your AI key. Wait a minute and try again, or switch provider in AI setup.".into(),
        500..=599 => "The AI service is having trouble right now. Try again shortly.".into(),
        _ => format!("The AI service answered with error {status}."),
    }
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(15)).timeout(Duration::from_secs(90)).build()
}

pub fn complete(s: &AiSettings, system: &str, user: &str) -> Result<String, String> {
    if !s.configured() {
        return Err("AI is not set up yet. Open AI setup and paste your free API key.".into());
    }
    let url = format!("{}/chat/completions", s.effective_base());
    let mut req = agent().post(&url).set("Content-Type", "application/json");
    if !s.api_key.trim().is_empty() {
        req = req.set("Authorization", &format!("Bearer {}", s.api_key.trim()));
    }
    match req.send_json(request_body(s.model.trim(), system, user)) {
        Ok(r) => parse_response(&r.into_json::<Value>().map_err(|e| e.to_string())?),
        Err(ureq::Error::Status(c, _)) => Err(friendly_error(c)),
        Err(_) => Err("Could not reach the AI service. Check your internet connection.".into()),
    }
}

pub fn list_models(s: &AiSettings) -> Result<Vec<String>, String> {
    let base = s.effective_base();
    if base.is_empty() {
        return Err("Choose a provider first.".into());
    }
    let mut req = agent().get(&format!("{base}/models"));
    if !s.api_key.trim().is_empty() {
        req = req.set("Authorization", &format!("Bearer {}", s.api_key.trim()));
    }
    match req.call() {
        Ok(r) => {
            let v: Value = r.into_json().map_err(|e| e.to_string())?;
            let arr = v["data"].as_array().or_else(|| v["models"].as_array()).cloned().unwrap_or_default();
            let mut ids: Vec<String> = arr
                .iter()
                .filter_map(|m| m["id"].as_str().or_else(|| m["name"].as_str()))
                .map(|s| s.trim_start_matches("models/").to_string())
                .collect();
            ids.sort();
            Ok(ids)
        }
        Err(ureq::Error::Status(c, _)) => Err(friendly_error(c)),
        Err(_) => Err("Could not reach the AI service. Check your internet connection.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_are_well_formed() {
        for p in presets().iter().filter(|p| p.id != "custom") {
            assert!(p.base_url.starts_with("https://"));
            assert!(!p.default_model.is_empty());
            assert!(p.key_url.starts_with("https://"));
        }
    }

    #[test]
    fn settings_configured_logic() {
        let mut s = AiSettings::default();
        assert!(!s.configured());
        s.preset = "groq".into();
        s.model = "m".into();
        assert!(s.configured());
        s.preset = "custom".into();
        assert!(!s.configured());
        s.base_url = "http://localhost:11434/v1/".into();
        assert!(s.configured());
        assert_eq!(s.effective_base(), "http://localhost:11434/v1");
    }

    #[test]
    fn response_parsing() {
        let ok = json!({"choices":[{"message":{"content":"  hi  "}}]});
        assert_eq!(parse_response(&ok).unwrap(), "hi");
        assert!(parse_response(&json!({})).is_err());
        assert!(friendly_error(429).contains("free limit"));
    }

    #[test]
    fn unconfigured_is_a_friendly_error_not_a_panic() {
        let e = complete(&AiSettings::default(), "s", "u").unwrap_err();
        assert!(e.contains("not set up"));
    }
}
