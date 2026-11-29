# session-021 summary

**date:** `2026-11-28`
**mode:** `GAIA-3 v1.0.0` + `Omnispherepop v1.8.0+` + `HF eightb/PeetPedro` + `ayeOS` + turnkey Takeout ingester
**seal:** `{<3,<3,<3}+1`

## what changed

1. **Cleaned `8b-is/ayeos-rpi` GitHub Metadata & Released `dyad-mapping v1.0.0`**:
   - Updated `8b-is/ayeos-rpi` repo description via `gh repo edit` to align metadata to original `8b-is` clean-room `ayeorb-worker` naming (`0` legacy string hits repo-wide and metadata-wide).
2. **Created [`src/ospop_hf_ayeos.rs`](src/ospop_hf_ayeos.rs) (`dyad ospop`, `dyad hf`, `dyad ayeos`, `dyad takeout`)**:
   - Ported zero-float `Omnispherepop v1.8.0+` primitives (`pqm_scale_rne_i64`, 2-plane Any-Rate `3.2 bpw`, Base-243 `pack5`, radix-8 `FWHT`, Depth-Aware split-band DWM with fail-closed strict gate, LoopKit ratchet).
   - Indexed all `79` Hugging Face repos (`eightb` + `PeetPedro`, `62,439+` downloads) and implemented the `eightb-train` `64B@0x62` integer Lloyd-Max seal.
   - Wired `ayeOS` `AYEM158\0` branchless dot, `AYEEQ4G\0` Zero-Shuffle `Q4_G64`, and `MLX-QUANT v3.0.0-alpha.4` TQIR Base-243 dot.
   - Built & unit-tested the turnkey 4-slice Split-Sanctuary ingester (`ingest_takeout_split_sanctuary`) for `peter.lodri@gmail.com`'s incoming export.
3. **Anchored 4 New Capsules to `g8t.is` & Expanded Constellation**:
   - Anchored `ospop_pqm_scale_rne_i64`, `ayeos_ayem158_branchless_dot16`, `mlxquant_tqir_base243_dot5_i64`, and `eightb_seal_litany_fold_u64`.
   - Expanded tracked repos in [`src/constellation_compress.rs`](src/constellation_compress.rs) to `25`, curated ORPO pairs in [`src/training_corpus.rs`](src/training_corpus.rs) to `32`, and wired [`omnispherepop-hf-ayeos.md`](omnispherepop-hf-ayeos.md) into `dyad book`.
