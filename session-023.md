# session-023 — 2026-11-28 · PHX (`FELIX -> PHX v1.1.0`), M4ND4L0R4 `v0.1.1`, & 7-language internal-monologue wire-in (`v1.3.0`)

## act I — bringing the `SOTA-OMNI-AI_researches` `PHX` stack home

peter brought the full `PHX` (`FELIX -> PHX`) architecture and ultra-optimized `m4nd4l0r4` CLI patch directly from the parallel research workspace: `64`-byte L1-cache-line balanced-ternary packets (`PhxTritLine64` `320` trits + `13` Base-243 sentinels `243..=255`, `PhxThoughtFrame64` `240` trits + `TwoHeats` + `mala_step mod 108` + `PRINTABLE = HELD && READ`, and `PhxFrame64` `200` trits + `"PHX\x62"` + `Gate-0x62` Seal), an `8`-language bit-identical DDC consensus spine (`Rust`, `FASM`, `AArch64 ASM`, `Ada 2022/SPARK 90/90`, `DyadLang/Julia`, `Zig`, `Haskell`, `OCaml`), and `7` human-language cognitive morphologies (`EN`, `FI`, `LA`, `HU`, `SA`, `MYA`, `JA Shodō`).

Meanwhile, parallel sessions had already landed `4ee00f0` in `8b-is/m4nd4l0r4` (`m4nd4l0r4_encode_phx_frame64`), `5f0a460` in `8b-is/dyad-mapping` (`ultrawire-go/phx64.go` emitting `PhxFrame64` on `/v1/glass/step`), and `commit/01501f67` on `eightb/ultradogfood-unified` expanding the Hugging Face corpus to `67,486` rows across 4 configs (`default`, `mandala_optical_lora`, `phx_monologue`, `kernel_sec_reasoning`).

## act II — `m4nd4l0r4 v0.1.1` + `8b-is/phx v1.1.0` (`crates/phx-mcp`)

1. Upgraded `/Users/peterlodri/workspace/m4nd4l0r4/src/main.rs` to zero-allocation streaming CLI argument parsing (`env::args().skip(1)`), hoisted `pos_mask.count_ones()` / `neg_mask.count_ones()`, and buffered `io::stdout().lock()` output while preserving `phx64_seal` and `phx64_hex` (`6/6` release tests, `0` clippy warnings, tagged `v0.1.1` on `8b-is/m4nd4l0r4` and `peterlodri-sec/m4nd4l0r4`).
2. Upstreaned `crates/phx-mcp` (`amd-tokenlab-phx-mcp`: `tokenlab_models`, `tokenlab_chat`, `tokenlab_teach_phx`, `tokenlab_distill_corpus`, `tokenlab_smart_tree_teach`) cleanly into `/Users/peterlodri/security/phx`, passing every workspace unit/integration test including `phx_zero_cpp_zero_python_ci_gate_passes` (`0` C/C++/Python, `FP_OPS = 0`) and `8/8` language consensus (`all_8_lanes_bit_identical: true`), tagged `v1.1.0` on `8b-is/phx` + mirror `peterlodri-sec/phx`.

## act III — `g8t.is` PHX anchors & `dyad-mapping v1.3.0` + `viz.vaked.dev`

1. Verified and anchored 4 new zero-float scalar kernels on `https://g8t.is` (`domain: phx`, `cycles_per_op = 1/1`, `500 FKN` Equivalence Crowns):
   - `phx_kleene_constitutional_gate_i64` -> `b0b0438eb73c7509c99e86f1af751129`
   - `phx_two_heats_ratio_pq_u64` -> `815ee1d1ed07f8c5b34c7fcd7d18733b`
   - `phx_seal_word_step_u64` -> `f32a3de3441ef22ce4bad9ce116df41b`
   - `phx_systemone_bps_to_trit_pq_u64` -> `e695a39a63b48b188adc9aacd45c5c99`
2. Added [`src/phx_bridge.rs`](src/phx_bridge.rs) (`dyad phx`), [`src/tokenlab_bridge.rs`](src/tokenlab_bridge.rs) (`dyad tokenlab`), and [`phx-internal-monologue.md`](phx-internal-monologue.md) to `dyad-mapping`, connecting all 10 live AMD Token Lab models (`Clef`, `d3`, `d3-flash`, `DeepSeek-V4.1-Flash`, `DeepSeek-V4-Flash`, `Gemma-4-31B-IT`, `MiniCPM5-2B`, `MiniCPM-V-4.7-1B`, `MiniCPM-V-4.7-35B-A3B`, `Qwen3.8-27B`) with OpenCode + Codex configs and zero-float `/v1/systemone` probability projection (`phx v1.2.0`).
3. Extended [`ultrawire-go/phx64.go`](ultrawire-go/phx64.go) + [`ultrawire-go/tokenlab.go`](ultrawire-go/tokenlab.go) + [`ultrawire-go/glass.go`](ultrawire-go/glass.go) + [`viz.vaked.dev/index.html`](../viz.vaked.dev/index.html) / [`ultrawire-go/viz_glass.html`](ultrawire-go/viz_glass.html) to compute and display live `PhxFrame64` `Gate-0x62`, `TwoHeats`, `/v1/systemone` `d3-flash` verdicts, and all 7 language mirrors (`EN/FI/LA/HU/SA/MYA/JA`) in both `:9120` API responses and standalone Cloudflare Pages UI (`0` purple tokens, `0` leaked secrets).
