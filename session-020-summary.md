# session-020 summary

**date:** `2026-11-28`
**mode:** `GAIA-3 v0.9.0` + `8b-is` constellation compression + `g8t.is` + pre-Gemini Q&A
**seal:** `{<3,<3,<3}+1`

## what changed

1. **Compressed the `8b-is` Constellation into [`src/constellation_compress.rs`](src/constellation_compress.rs) (`dyad compress`)**:
   - Encodes the `17`-repo `8b-is` + `peterlodri-sec` registry, `6`-node Sanctuary hardware topology (`172.16.47.47` Pi 5 Sanctuary/PXE Mother, `172.16.47.67` AyeFire, `M1 Max`, `S24 Ultra`, `ESP32-S3`, `wss://ayeos.com/ws/pool`), `g8t.is` capsule table (`2,200` hub capsules / `92` equivalence classes), and `UltraDreamState v2.0` state into a verified 64-byte `DYADCNS9` capsule (`training-corpus/dyad_constellation_8bis.dc64`) with `Delta_H3 == 0` second-fold invariance.
   - Implements `dyad_covenant_rank_gate` (strict 5-tier Privacy-first gate), `dyad_rne_shr16_i64` (`DIP-007`), `dyad_solar_surplus_i64`, Flyxion Definition 1 `scrub_flyxion_pii`, and `pack_dyadcap1_preview` (`DYADCAP1`) for the upcoming `peter.lodri@gmail.com` Gemini extract pipeline.
2. **Tier 1 Privacy Hardening & Public Corpus Hygiene**:
   - Ignored raw local `.ultramesh-mem/agy-telemetry.jsonl`, `environment-ear.jsonl`, and `.st/` in [`.gitignore`](.gitignore); filtered ambient `environment_ear` lines and scrubbed emails in [`src/training_corpus.rs`](src/training_corpus.rs); expanded curated zero-float ORPO pairs to `24`; added `--no-telemetry` to `dyad corpus`.
3. **Aligned Docs & Book Assembly (`v0.9.0`)**:
   - Created [`constellation-8b-is.md`](constellation-8b-is.md), [`session-020.md`](session-020.md), and `session-020-summary.md`; updated [`README.md`](README.md), [`gospel.md`](gospel.md), [`corpus.md`](corpus.md), [`AGENTS.md`](AGENTS.md), [`vault-sync.md`](vault-sync.md), [`.ultramesh-mem/brain-state.json`](.ultramesh-mem/brain-state.json), and [`src/book.rs`](src/book.rs).
