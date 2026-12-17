# Stashflow

Instant automated local file organization

A lightweight desktop utility that automatically routes incoming downloads into designated folders based on customizable rules. It operates locally with zero cloud dependence to ensure complete file privacy.

**Free. Small. Private.** Works offline. No account, no tracking.

## Download

Get the file for your system from the [latest release](https://github.com/Manish2001bro/stashflow/releases/latest):

| System | File |
|---|---|
| Windows | `…-setup.exe` |
| macOS | `….dmg` |
| Linux | `.AppImage` or `.deb` |
| Android | `….apk` |

New to this? Follow the [step-by-step install guide](INSTALL.md).

## Features

- **Rule-Based Routing** — Evaluate incoming files against customizable extension and size rules to move them to target directories
- **Duplicate Finder** — Scan directories using SHA-256 hashing to locate identical files
- **Background Watcher** — Monitor specified local directories for new file events
- **Tray Controller** — System tray menu to pause sorting, open settings, or view recent logs

## Optional AI features (bring your own key)

Some features can use AI. You plug in **your own free key** (Google Gemini, Groq or OpenRouter) under **⚙ AI setup**. The key is stored only on your device and sent only to the provider you pick. See [INSTALL.md](INSTALL.md#optional-turn-on-ai-free).

## Build from source

```
cargo test -p stashflow-core
npx @tauri-apps/cli@2 build
```

## For the maintainer: ads

Ads are **off** by default. All ad settings live in one file, `ui/ads.config.json`. Set `"enabled": true`, choose a provider (`house`, `custom_html`, `adsense`), fill in its IDs and enable the slots you want. No code changes needed.

License: MIT
