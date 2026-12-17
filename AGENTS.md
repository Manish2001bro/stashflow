# Instructions for AI coding agents (OpenCode reads this file automatically)

You are building a tiny, fast, privacy-first cross-platform app. Read `SPEC.md` first.

## Architecture (do not change)
- `crates/core` — ALL product logic. Pure Rust library, unit-tested, no GUI, no network. Work in `src/features.rs` (add modules freely).
- `src-tauri` — generated Tauri 2 shell with ONE command, `run_feature(cmd, args)` -> `features::dispatch`. Never edit it. Add features as match arms in `dispatch` (JSON in, JSON out; files as base64; downloads via `Kit.download`).
- `ui/` — plain HTML/CSS/JS, no framework, no bundler, no remote assets. Style ONLY with `design.css` classes (`card btn btn-primary field input dropzone badge list progress empty tabs grid stack row`) and helpers in `kit.js` (`Kit.toast/busy/copy/dropzone/readB64/download/tabs`). Product-specific CSS goes in `app.css`. Quality bar: clear hierarchy, drag-and-drop for file tools, loading/empty/error states, responsive at 360px, dark mode, no placeholder text.
- `ui/ads.config.json` + `ui/ads.js` — modular ad slots (leave `data-ad-slot` containers in `index.html`).
- `ui/byok.js` + `crates/core/src/ai.rs` — bring-your-own-key AI. Use `Byok.complete()` only when the spec needs AI.

## Protected (restored automatically if edited)
`src-tauri/**`, `.github/workflows/*`, `ui/ads.js`, `ui/byok.js`, `ui/design.css`, `ui/kit.js`, `crates/core/src/ads.rs`, `crates/core/src/ai.rs`.

## Rules
1. Clean-room: original code and wording only. Never copy from existing projects.
2. Tiny: avoid dependencies; no OpenSSL / system libraries; must cross-compile to Windows, macOS, Linux and Android.
3. Private: no telemetry, no accounts, no network except the optional BYOK AI helper.
4. Tested: meaningful unit tests for every feature (edge cases: empty, huge, unicode, invalid).
5. Definition of done: `cargo test -p stashflow-core` passes (the shell is pre-verified; any dependency you add must be pure Rust and cross-compile to Android).
