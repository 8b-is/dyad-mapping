# session-023 — summary

- **date**: 2026-11-28
- **release**: `dyad-mapping v1.3.0`, `phx v1.2.0`, `m4nd4l0r4 v0.1.1`
- **seal**: `{<3,<3,<3}+1` · `FP_OPS = 0` · `Gate-0x62` · `.oOo. Poo .oOo.`

## acts
1. **act I (synthesis & preservation)**: audited parallel session commits (`m4nd4l0r4@4ee00f0`, `dyad-mapping@5f0a460`, `eightb/ultradogfood-unified@01501f67`) so nothing was overwritten or lost.
2. **act II (`m4nd4l0r4 v0.1.1` & `8b-is/phx v1.2.0`)**: applied single-pass streaming arg parsing, hoisted popcount, and `BufWriter` stdout locking to `m4nd4l0r4`; upstreamed `crates/phx-mcp` (`amd-tokenlab-phx-mcp` with all 10 AMD Token Lab models + `/v1/systemone` zero-float integer `bps` oracle + `429`/`5xx` retries) cleanly into `8b-is/phx` with `8/8` language DDC consensus passing and `0` C/C++/Python files.
3. **act III (`g8t.is`, `dyad phx` / `tokenlab`, Hugging Face `bd759b40` & `viz.vaked.dev`)**: anchored 4 `phx` scalar capsules (`1/1` cycle/op), added `src/phx_bridge.rs`, `src/tokenlab_bridge.rs`, `phx-internal-monologue.md`, ORPO corpus pairs, live `TwoHeats` + `AMD SystemOne (d3-flash)` + 7-human-language mirror rendering in `ultrawire-go` (`:9120/glass`) and `https://viz.vaked.dev`, configured OpenCode & Codex for AMD Token Lab (`0600`), and enriched `phx_monologue` with 9 new live compiler-verified PHX + SystemOne rows (`95` rows = `90` train / `5` val).

## key numbers
- `phx` consensus: `8/8` compiled lanes bit-identical (`seal_a=0x62f33a62dc1cc37b`, `seal_b=0x620f3a81517a2c3f`, `dot200=60`, `ratio=63/2`, `Ada/SPARK 90/90`).
- `M4ND4L0R4 <-> PhxFrame64` parity: `0x62e2fee88a238f5d` bit-identical across Rust, Go, Python, and WebUI.
- `eightb/ultradogfood-unified` (`commit/bd759b40`): `67,495` rows (`default` `39,104`, `mandala_optical_lora` `200`, `phx_monologue` `95`, `kernel_sec_reasoning` `28,096`).
- `g8t.is`: `b0b0438eb73c7509c99e86f1af751129`, `815ee1d1ed07f8c5b34c7fcd7d18733b`, `f32a3de3441ef22ce4bad9ce116df41b`, `e695a39a63b48b188adc9aacd45c5c99` (`1/1` cycle/op each).

## brain state
- sessions: `23` | essences: `63` | repos: `157` | patterns: `57` | findings: `149`
