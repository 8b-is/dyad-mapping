# Sovereign Lens (`8b-is` · `v1.8.0`)

Unified Manifest V3 browser extension & optical lens bridge supporting **Google Chrome**, **Apple Safari (macOS 27.2)**, and **Qwave (`8b-is/qwave`)** with strict zero-purple Deep Signal CSS and zero-float integer `ID1P` / `Gate-0x62` verification.

## Features

- **`ID1P` (`X-ID1-Pref`) Exact 16-Byte Presentation Packet**: Live integer packing & `CRC-16/CCITT-FALSE` verification (`494431500100109b656e0450af0081d0` default preset, `FLAG_VETO_PURPLE = 1 << 2`).
- **Zero-Purple Reader Lens (`lens-content.css` + `lens-content.js`)**: Deep obsidian `#05080f` / `#e6f4ff` / `#4ecdc4` / `#00e5ff` typography measure + runtime purple/violet color scrubber (`Alt+Shift+L` toggles the Shadow-DOM on-page HUD).
- **`PHX` 7-Language Lens & `Gate-0x62` Seal**: FNV-1a + `byte[63] === 0x62` continuity seal across `EN`, `FI`, `LA`, `HU`, `SA`, `MYA`, and `JA`.
- **`MEM|8` + `120 Hz` Smart-Lens Bridge**: Distills pages/selections to `http://127.0.0.1:9120/v1/cheet/chat` (or `:8888/mem8/remember`) and launches `http://127.0.0.1:9120/lens` (`viz.vaked.dev/#lens`).

## Browser Setup

1. **Google Chrome (`chrome://extensions`)**: Enable *Developer mode* -> *Load unpacked* -> select `/Users/peterlodri/workspace/dyad-mapping/browser-lens`.
2. **Apple Safari (`macOS`)**: Run `bash scripts/build-safari.sh` to generate & build the signed-ready Safari Web Extension app (`is.8b.Sovereign-Lens`) in `/Users/peterlodri/forge-workspace/target-safari-lens`.
3. **Qwave (`8b-is/qwave`)**: `BrowserEnvironment` auto-installs `sovereign-lens` via `QWAVE_LENS_DIR` or `~/Library/Application Support/Qwave/extensions/sovereign-lens`, and `NavigationCoordinator` reconciles both `js` and `css` content scripts per main-frame navigation cleanly in `ExtensionContentWorld.isolated`.
