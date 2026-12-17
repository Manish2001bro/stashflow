# Stashflow — product spec

> Instant automated local file organization

A lightweight desktop utility that automatically routes incoming downloads into designated folders based on customizable rules. It operates locally with zero cloud dependence to ensure complete file privacy.

## MVP features
1. **Rule-Based Routing** — Evaluate incoming files against user-defined extension and size rules to move them to target directories.
   - Acceptance: A file matching a rule is successfully moved to the target folder within 100ms of creation.
2. **Duplicate Finder** — Scan a target directory using SHA-256 hashing to locate and list identical files for safe removal.
   - Acceptance: Identical files are accurately identified and can be deleted with a single click preview.
3. **Background Watcher** — Monitor specified local directories continuously using native filesystem events without polling.
   - Acceptance: New files dropped into the watched folder trigger the sorting engine immediately.
4. **Tray Controller** — Provide a minimal system tray menu to pause sorting, open settings, or view recent logs.
   - Acceptance: Clicking the tray icon toggles the menu and closing the window minimizes to tray instead of quitting.

## Core API (suggested)
- pub fn evaluate_and_sort(file_path: &str, rules_json: &str) -> Result<String, String> -> Evaluates file against rules and performs move operation
- pub fn scan_duplicates(dir_path: &str) -> Result<String, String> -> Scans directory and returns JSON list of duplicate file groups
- pub fn get_recent_logs() -> String -> Retrieves JSON array of recent file movement history

## Screens
- Main Dashboard (Active rules and recent sorting logs)
- Rule Editor (Condition builder for file type, size, and destination)
- Duplicate Reviewer (Side-by-side preview of duplicates with delete actions)
- Settings (Watched folders and startup behavior)

## Non-goals
- Cloud sync or backup integration
- Machine learning file categorization
- Network share monitoring
- Automated archive extraction

## AI (BYOK)
needs_ai: false


## Performance targets
File sorting latency under 100ms per file, background memory footprint under 25MB RAM.
