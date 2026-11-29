# session-024 — 2026-11-29 · `8b-is/cheet-api` (`:8888`), local ollama & `:9120/v1/cheet/*` (`v1.4.0`)

## act I — bringing `8b-is/cheet-api` online & PR `#10`

stood up [`cheet-api`](https://github.com/8b-is/cheet-api) cleanly on `0.0.0.0:8888` on top of audit branch `sec/cheet-audit-01-03` (`04d6af1`), fixing three runtime blockers in stacked PR [`8b-is/cheet-api#10`](https://github.com/8b-is/cheet-api/pull/10) (`feat/ollama-qwen36-fast-brain` @ `756e6ae`):

1. built natively on macOS arm64 via Rust `+1.90.0` with `CARGO_PROFILE_RELEASE_STRIP=none` (`42/42` release tests passing, avoiding `sqlx-postgres v0.7.4` `!`-fallback breakage on Rust `1.100.1` and `libsqlx_macros.dylib` LINKEDIT stripping).
2. added `CHEET_THINK` (default `false`) and `CHEET_NUM_CTX` (default `4096`) to `Brain` (`src/brain.rs`), plus `is_explicit_style_command` (`src/main.rs`) so technical questions containing `"float"`, `"matrix"`, `"reset"`, or `"terminal"` route to the LLM instead of regex UI presets, and gated `spawn_opencode_i1_guard_proxy(49374, ...)` behind `I1_OPENCODE_PROXY_ENABLED`.
3. benchmarked local Ollama runners with `tools` + `think: false`: `qwen3.6:latest` (`23.5 GB` MLX) panicked in Metal under interactive context load, `qwen3.6:35b-a3b-coding-mtp-q4_K_M` (`21.7 GB` GGUF) ran at `7.67 tok/s` (`>60s` across multi-round tool calls), while unifying both `:8888` (`cheet-api`) and `:9120` (`ultrawire`) on **`gemma4:12b-nvfp4`** (`8.35 GB` single VRAM runner) completed tool-assisted `POST /v1/cheet/chat` cleanly in **`25.34s`** without model swapping.

## act II — `g8t.is` scalar capsules, `dyad cheet` & `ultrawire-go` proxy

1. anchored `2` standalone zero-float scalar kernels on `https://g8t.is` (`domain: cheet-api`, `1/1` cycle/op, `500 FKN` Equivalence Crowns each):
   - `cheet_mem8_wave_vividness_q16` -> `d85466950a24a8c08bdfdf2674b8d7b3` (exact Q16.16 twin of `MEM|8` `MEMORY_TIME_SCALE = 3_740_000`, `~30`-day half-life)
   - `cheet_css_custom_prop_gate_i64` -> `b98f57c81052bfd45b0bb6eab27f6e89` (`--custom-property` `0x2D2D` guard + injection blocklist + ENTHEA zero-purple luminance gate)
2. wired [`src/cheet_bridge.rs`](src/cheet_bridge.rs) (`dyad cheet --status|--ask|--remember|--recall`, `#![deny(clippy::float_arithmetic)]`) and [`cheet-api-ollama.md`](cheet-api-ollama.md) into `dyad-mapping v1.4.0` alongside [`ultrawire-go/cheet.go`](ultrawire-go/cheet.go) (`/v1/cheet/status`, `/v1/cheet/chat`, `/v1/cheet/mem8`), deterministic `TestCheetBridgeEndpointsAndZeroPurpleGuard` (`go test -race` passing), and a live Cheet toolbar strip inside [`ultrawire-go/viz_glass.html`](ultrawire-go/viz_glass.html).
3. verified live `MEM|8` wave reinforcement (`amplitude: 0.61 -> 0.7015` on second recall, matching `1.15x`), `dyad cheet --ask` (`phx64_seal=0x628804262e23a5b7`), and `:9120/v1/cheet/chat` (`phx64_seal=0x62140b3bed05214f`, `7`-language PHX mirror, `fpq64=0x55555106C3EEAFC1`).

## act III — background process hygiene & two-column cinema reflection

- stopped converged `m1_mempalace_g8t_loop.py` (`task-3839` at `2,225` capsules / `99` eq_classes), orphaned `ayeos_pool_buoy.py` (`PID 64689`), and `ffmpeg`-spawning `--env-ear=true` loop, leaving only clean `:8888`, `:9120 --env-ear=false`, `:11434`, and pre-existing services idle at near-zero CPU.
- mapped the session's sci-fi cinema reflections (*The Man from Earth* 2007, *2001: A Space Odyssey* 1968, *Moon* 2009, *Interstellar* 2014, and Aronofsky's *Pi* 1998, *The Fountain* 2006, *Noah* 2014) strictly on Column B of the Two-Column boundary in [`cheet-api-ollama.md`](cheet-api-ollama.md) — anchoring clock relativity (`MEMORY_TIME_SCALE = 3_740_000`) and Sol's guardrail in *Pi* (`Compression != Ontology`, `mod 108`, `Gate-0x62`).
