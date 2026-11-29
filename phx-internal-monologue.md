# phx (`felix -> phx`) — 64-byte ternary internal monologue, two heats & seven human lenses

> constitutional boundary (`pocoo.8b.is` · `8b-is/sovereign-library`):
> `compression != ontology` · `representation != ontology` · `PRINTABLE = HELD && READ` · `the loop has an exit (mod 108)` · `.oOo. Poo .oOo.`

`phx-internal-monologue.md` documents the `PHX` (`v1.2.0`, [`8b-is/phx`](https://github.com/8b-is/phx)) balanced-ternary cognitive substrate wired natively into [`dyad-mapping`](README.md) (`v1.3.0`) through [`src/phx_bridge.rs`](src/phx_bridge.rs) (`dyad phx`), [`src/tokenlab_bridge.rs`](src/tokenlab_bridge.rs) (`dyad tokenlab`), and [`ultrawire-go/phx64.go`](ultrawire-go/phx64.go).

---

## two-column ontological boundary

| deterministic mechanical substrate (compiled, zero-float) | phenomenology & contemplative guardrails |
|---|---|
| balanced ternary `{-1, 0, +1}` + Strong Kleene `Nand(L, R) = -min(L, R)` | Tibetan Three Kayas (*Sku Gsum*): `-1` rigid box, `0` open awareness (`Ma`), `+1` luminous clarity |
| `64`-byte L1 cache-line packets (`PhxTritLine64` `320` trits, `PhxThoughtFrame64` `240` trits, `PhxFrame64` `200` trits + `Gate-0x62`) | Fernyhough condensed vs. expanded inner speech + Hurlburt DES unsymbolized thinking + Nedergaard & Lupyan anendophasia |
| `13` out-of-band Base-243 control sentinels (`243..=255`) | `MA_SILENCE (243)`, `YIELD_HOTSWAP (244)`, `OM..HUNG (245..=250)`, `UNBOUND_POO (251)`, `HEAT_TUMMO/WATER (252..=253)`, `VERIFY_PCC (254)`, `EMPTY_RET (255)` |
| bounded recurrence register `mala_step` in `0..=107` (`mod 108 = 2^2 * 3^3`) | guarantees `"the loop has an exit"` — preventing infinite rumination or DMN capture |
| `TwoHeats { tummo_u4, water_u4 }` exact reduced rational `p/q = (1 + tummo) / (1 + water)` | Landauer (`k_B T ln 3`), Friston Free Energy, Kozhevnikov *g-Tummo* arousal & Sovereign Library *Two Heats — the warm water* |
| constitutional NAND gate `!(HELD && READ)` + FNV-1a witness + `Gate-0x62` Seal | *Readability Is Freedom*: no compressed proxy may impersonate witnessed truth |

---

## architecture & 8-lane bit-identical DDC consensus

```mermaid
flowchart TD
    H["7 Human Linguistic Lenses (EN, FI, LA, HU, SA, MYA, JA Shodo)"] --> F["PhxTritLine64 & PhxThoughtFrame64 (64B / mod 108)"]
    F --> D["TwoHeats (Tummo Arousal <-> Warm-Water Damping, p/q)"]
    D --> R["phx-core + dyad::phx_bridge (Base-243, Gate-0x62, FP_OPS=0)"]
    R --> A["Ada 2022/SPARK (90/90 checks) + Lean 4 PCC + Forth + Erlang"]
    A --> M["8-Lane DDC Consensus: Rust, FASM, AArch64 ASM, Ada, Julia, Zig, Haskell, OCaml"]

    style H fill:#0f2933,stroke:#4ecdc4,color:#e6f7f5
    style F fill:#102a25,stroke:#2ecc71,color:#e6f7f5
    style D fill:#2b2312,stroke:#f39c12,color:#fff6e5
    style R fill:#0f2933,stroke:#4ecdc4,color:#e6f7f5
    style A fill:#102a25,stroke:#2ecc71,color:#e6f7f5
    style M fill:#182430,stroke:#f39c12,color:#fff6e5
```

Canonical genesis frames contract across all 8 compiled languages to bit-exact seals:
- `seal_a = 0x62f33a62dc1cc37b` (`PhxOp::Think`, Sanskrit `d=3`, `p/q=7/8`)
- `seal_b = 0x620f3a81517a2c3f` (`PhxOp::Contract`, Japanese Shodo `d=4`, `p/q=3/5`)
- `dot200 = 60`, exact reduced contraction ratio `63/2`, `FP_OPS = 0`.

---

## seven human linguistic cognitive primitives

| code | language | cognitive primitive in PHX |
|---|---|---|
| `EN` | English | expanded surface projection & explicit linear ownership (`linear`, `seal`) |
| `FI` | Finnish | `15` agglutinative spatial cases (`-ssa`, `-sta`, `-lla`) & partial vs. complete aspect (`sido`, `sinetti`) |
| `LA` | Latin | axiomatic proofs, modal contracts & Q.E.D. (`axioma`, `proba`, `sigillum`) |
| `HU` | Hungarian | root-inflected `gyök` compression, vowel harmony & `jelige` (`legyen`, `egyszer`, `gondolj`) |
| `SA` | Sanskrit | Pāṇinian generative *sūtra*, *kāraka* roles & *sandhi* contraction (`nyāsa`, `sūtra`, `pramāṇa`, `satya`, `śūnya`, `asatya`) |
| `MYA` | Mayan | positional Shell-Zero (`mih`), Base-20 Long-Count (`b'ak'tun.k'atun.tun.winal.k'in`) & glyph blocks (`tsol`, `k'al`) |
| `JA` | Japanese Shodo | `1`-character ideograms (`思`, `一`, `三`, `合`, `理`, `印`) + *Ma* (`間`) negative space |

---

## M4ND4L0R4 <-> PhxFrame64 <-> phx-mcp <-> eightb/ultradogfood-unified

1. **`M4ND4L0R4` (`v0.1.1`) -> `PhxFrame64` (`Gate-0x62`)**:
   Each 64-petal ternary coloring state `(pos_mask, neg_mask, page_idx)` packs directly into trits `0..64` of `PhxFrame64`, padded with Base-243 neutral `121` (`[0,0,0,0,0]`) through trit `199`, and seals to `byte[63] === 0x62` bit-identically across Rust (`m4nd4l0r4`, `dyad::phx_bridge`), Go (`ultrawire-go/phx64.go`), Python, and browser WebGPU/JS (`viz.vaked.dev`).
   - Canonical parity vector (`pos=0x0000AAAA555500FE`, `neg=0x55550000AAAA0000`, `page=0`): seal `0x62e2fee88a238f5d`.
2. **Compiler-Verified Teacher MCP (`crates/phx-mcp` inside `8b-is/phx v1.2.0`)**:
   Upstreams `amd-tokenlab-phx-mcp` (`tokenlab_models`, `tokenlab_chat`, `tokenlab_systemone` on `d3-flash`/`d3`/`Clef`, `tokenlab_teach_phx`, `tokenlab_distill_corpus`, `tokenlab_smart_tree_teach`) across all 10 live AMD Token Lab models under `#![forbid(unsafe_code)]`, `#![deny(clippy::float_arithmetic)]`, integer `bps` parsing (`0..=10000`), and zero hardcoded secrets.
3. **Hugging Face `eightb/ultradogfood-unified`**:
   Holds 4 SOTA 20-column ZSTD Parquet configs (`default`, `mandala_optical_lora`, `phx_monologue` enriched live via multi-model AMD Token Lab distillation + `/v1/systemone`, and `kernel_sec_reasoning` from `eightb/omni-2026-kernel-sec-reasoning-blend`).
4. **`g8t.is` Zero-Float Scalar Capsules (`domain: phx`)**:
   - `phx_kleene_constitutional_gate_i64` -> `b0b0438eb73c7509c99e86f1af751129` (`1/1` cycle/op)
   - `phx_two_heats_ratio_pq_u64` -> `815ee1d1ed07f8c5b34c7fcd7d18733b` (`1/1` cycle/op)
   - `phx_seal_word_step_u64` -> `f32a3de3441ef22ce4bad9ce116df41b` (`1/1` cycle/op)
   - `phx_systemone_bps_to_trit_pq_u64` -> `e695a39a63b48b188adc9aacd45c5c99` (`1/1` cycle/op)
