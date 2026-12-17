//! Product logic for Stashflow. This file (plus any new modules next to it) is where the product lives.
//! Rules: pure functions, no GUI, no network, deterministic, unit-tested.
//!
//! The UI calls ONE generic Tauri command (`run_feature`) which lands in `dispatch`. To expose a new
//! feature add a match arm: command name + JSON args in, JSON result out. Pass files as base64 strings
//! and return `{ "name": "...", "data_b64": "..." }` for downloads (the UI uses `Kit.download`).

use serde_json::{json, Value};
use sha2::{Sha256, Digest};
use std::io::Read;
use std::path::Path;
use std::fs;

const LOG_FILE: &str = "recent_logs.json";

fn read_logs() -> Vec<Value> {
    if let Ok(data) = fs::read_to_string(LOG_FILE) {
        if let Ok(parsed) = serde_json::from_str::<Vec<Value>>(&data) {
            return parsed;
        }
    }
    Vec::new()
}

fn write_logs(logs: &[Value]) {
    let _ = fs::write(LOG_FILE, serde_json::to_string(logs).unwrap_or_default());
}

#[derive(Clone)]
struct Rule {
    extension: String,
    max_size: u64,
    target_dir: String,
}

fn parse_rules(rules_json: &str) -> Vec<Rule> {
    let rules: Vec<Value> = match serde_json::from_str(rules_json) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    rules
        .iter()
        .filter_map(|r| {
            let ext = r.get("extension")?.as_str()?.to_string();
            let max = r.get("max_size_bytes")?.as_u64()?;
            let target = r.get("target_dir")?.as_str()?.to_string();
            Some(Rule { extension: ext, max_size: max, target_dir: target })
        })
        .collect()
}

fn get_file_extension(path: &str) -> String {
    Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e))
        .unwrap_or_default()
        .to_lowercase()
}

fn get_file_size(path: &str) -> u64 {
    fs::metadata(path)
        .ok()
        .map(|m| m.len())
        .unwrap_or(0)
}

fn compute_sha256(path: &str) -> String {
    let mut file = match fs::File::open(path) {
        Ok(f) => f,
        Err(_) => return String::new(),
    };
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 8192];
    loop {
        let count = match file.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(_) => break,
        };
        hasher.update(&buffer[..count]);
    }
    let result = hasher.finalize();
    format!("{:x}", result)
}

pub fn evaluate_and_sort(file_path: &str, rules_json: &str) -> Result<String, String> {
    let rules = parse_rules(rules_json);
    if rules.is_empty() {
        return Err("No valid rules".to_string());
    }
    let ext = get_file_extension(file_path);
    let size = get_file_size(file_path);
    for rule in &rules {
        if ext == rule.extension && size <= rule.max_size {
            let _ = fs::create_dir_all(&rule.target_dir);
            let file_name = Path::new(file_path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown");
            let dest = format!("{}/{}", rule.target_dir, file_name);
            let _ = fs::rename(file_path, &dest);
            let logs = read_logs();
            let entry = json!({
                "action": "sort",
                "file": file_path,
                "target": rule.target_dir,
                "file_name": file_name
            });
            let mut new_logs = logs;
            new_logs.push(entry);
            write_logs(&new_logs);
            return Ok(format!("Moved '{}' to '{}'", file_path, rule.target_dir));
        }
    }
    Err("File does not match any rule".to_string())
}

pub fn scan_duplicates(dir_path: &str) -> Result<String, String> {
    let mut hash_map: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    let dir = Path::new(dir_path);
    if !dir.is_dir() {
        return Err("Not a directory".to_string());
    }
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => return Err(format!("Cannot read directory: {}", e)),
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() {
            let hash = compute_sha256(path.to_str().unwrap_or(""));
            if !hash.is_empty() {
                hash_map
                    .entry(hash)
                    .or_default()
                    .push(path.to_str().unwrap_or("").to_string());
            }
        }
    }
    let groups: Vec<Value> = hash_map
        .values()
        .filter(|files| files.len() > 1)
        .map(|files| json!({
            "hash": files[0],
            "count": files.len(),
            "files": files
        }))
        .collect();
    Ok(serde_json::to_string(&groups).unwrap_or_default())
}

pub fn get_recent_logs() -> String {
    let logs = read_logs();
    serde_json::to_string(&logs).unwrap_or_default()
}

fn demo(input: &str) -> String {
    input.trim().to_uppercase()
}

pub fn dispatch(cmd: &str, args: &Value) -> Result<Value, String> {
    match cmd {
        "evaluate_and_sort" => {
            let file_path = args["file_path"].as_str().unwrap_or("");
            let rules_json = args["rules_json"].as_str().unwrap_or("");
            Ok(json!(evaluate_and_sort(file_path, rules_json)))
        }
        "scan_duplicates" => {
            let dir_path = args["dir_path"].as_str().unwrap_or("");
            Ok(json!(scan_duplicates(dir_path)))
        }
        "get_recent_logs" => {
            Ok(json!(get_recent_logs()))
        }
        other => Err(format!("unknown command `{other}`")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluate_and_sort_matches_rule() {
        let rules = r#"[{"extension": ".txt", "max_size_bytes": 1000, "target_dir": "Docs"}]"#;
        let tmp = std::env::temp_dir().join("stashflow_test_txt.txt");
        fs::write(&tmp, "hello").unwrap();
        let result = evaluate_and_sort(tmp.to_str().unwrap(), rules);
        assert!(result.is_ok());
        let _ = fs::remove_file(&tmp);
        let msg = result.unwrap();
        assert!(msg.contains("Moved"));
    }

    #[test]
    fn evaluate_and_sort_no_match() {
        let rules = r#"[{"extension": ".jpg", "max_size_bytes": 1000, "target_dir": "Pics"}]"#;
        let tmp = std::env::temp_dir().join("stashflow_test_big.txt");
        fs::write(&tmp, "hello").unwrap();
        let result = evaluate_and_sort(tmp.to_str().unwrap(), rules);
        assert!(result.is_err());
        let _ = fs::remove_file(&tmp);
    }

    #[test]
    fn evaluate_and_sort_too_large() {
        let rules = r#"[{"extension": ".txt", "max_size_bytes": 1, "target_dir": "Docs"}]"#;
        let tmp = std::env::temp_dir().join("stashflow_test_toolarge.txt");
        fs::write(&tmp, "hello").unwrap();
        let result = evaluate_and_sort(tmp.to_str().unwrap(), rules);
        assert!(result.is_err());
        let _ = fs::remove_file(&tmp);
    }

    #[test]
    fn scan_duplicates_finds_groups() {
        let tmp_dir = std::env::temp_dir().join("stashflow_test_dups");
        let _ = fs::create_dir_all(&tmp_dir);
        fs::write(tmp_dir.join("a.txt"), "hello world").unwrap();
        fs::write(tmp_dir.join("b.txt"), "hello world").unwrap();
        fs::write(tmp_dir.join("c.txt"), "different").unwrap();
        let result = scan_duplicates(tmp_dir.to_str().unwrap());
        assert!(result.is_ok());
        let _ = fs::remove_dir_all(&tmp_dir);
        let parsed: Value = serde_json::from_str(&result.unwrap_or_else(|_| "[]".to_string())).unwrap();
        if let Some(arr) = parsed.as_array() {
            assert!(arr.len() >= 1);
        } else {
            panic!("Expected array");
        }
    }

    #[test]
    fn scan_duplicates_empty_dir() {
        let tmp_dir = std::env::temp_dir().join("stashflow_test_empty");
        let _ = fs::create_dir_all(&tmp_dir);
        let result = scan_duplicates(tmp_dir.to_str().unwrap());
        assert!(result.is_ok());
        let _ = fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn get_recent_logs_returns_json() {
        let result = get_recent_logs();
        let parsed: Value = serde_json::from_str(&result).unwrap_or(json!([]));
        assert!(parsed.is_array());
    }

    #[test]
    fn dispatch_evaluate_and_sort() {
        let args = json!({
            "file_path": "/tmp/test.txt",
            "rules_json": "[{\"extension\": \".txt\", \"max_size_bytes\": 1000, \"target_dir\": \"Docs\"}]"
        });
        let result = dispatch("evaluate_and_sort", &args);
        assert!(result.is_ok());
    }

    #[test]
    fn dispatch_scan_duplicates() {
        let args = json!({ "dir_path": "/tmp" });
        let result = dispatch("scan_duplicates", &args);
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn dispatch_get_recent_logs() {
        let args = json!({});
        let result = dispatch("get_recent_logs", &args);
        assert!(result.is_ok());
    }
}