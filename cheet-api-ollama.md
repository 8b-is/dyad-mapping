# cheet-api & local ollama (`qwen3.6:latest`) bridge

> runtime wiring between `8b-is/cheet-api` (`127.0.0.1:8888`), local ollama (`127.0.0.1:11434`, `qwen3.6:latest`), `dyad cheet`, and the `:9120` go multiplexer (`ultrawire-go`).

---

## 1. architecture & subsystems

| layer | endpoint / module | role |
|---|---|---|
| HTTP Actix-Web Brain | `http://127.0.0.1:8888` (`cheet-api`, PR `#10` `756e6ae`) | tool-assisted markdown cheat-sheet brain, `is_explicit_style_command` regex guard, `CHEET_THINK=false`, `CHEET-AUDIT-01..04` hardening |
| Local Ollama Model | `http://127.0.0.1:11434` (`gemma4:12b-nvfp4` warm unified runner; `qwen3.6` GGUF/MLX available) | 100% local `8.3 GB` VRAM runner (`completion`, `vision`, `audio`, `tools`, `25.3s` tool-assisted `/v1/cheet/chat`) without model-swap stalls |
| MEM\|8 Wave Memory | SQLite FTS5 + `WaveInt` (`MEMORY_TIME_SCALE=3_740_000`) | 2-layer recall: FTS5 lookup ranked by exact 30-day half-life emotional wave liveness |
| Zero-Float Bridge | `src/cheet_bridge.rs` (`dyad cheet`) | zero-float Q16 vividness & `--custom-property` sanitizer, `PhxFrame64` `Gate-0x62` & `FpqTernary64` seals |
| Go Multiplexer | `ultrawire-go/cheet.go` (`:9120/v1/cheet/*`) | proxies `/v1/cheet/status`, `/v1/cheet/chat`, `/v1/cheet/mem8` with zero-purple enforcement |

---

## 2. zero-float invariants & `g8t.is` capsules

1. **`cheet_mem8_wave_vividness_q16`** (`g8t.is` capsule `d85466950a24a8c08bdfdf2674b8d7b3`, `1/1` cycle/op, `500 FKN`): exact Q16.16 twin of `MEM|8` slow-clock wave decay (`MEMORY_TIME_SCALE = 3_740_000`, `longevity_bps = 10_000..=20_000`).
2. **`cheet_css_custom_prop_gate_i64`** (`g8t.is` capsule `b98f57c81052bfd45b0bb6eab27f6e89`, `1/1` cycle/op, `500 FKN`): enforces `--custom-property` prefix `0x2D2D`, blocks `url(`, `expression`, `javascript:`, `@import`, `</`, `{`, `}`, `;`, and remaps purple tones onto `#00e5ff`.

---

## 3. two-column boundary: clocks, memory, and sol's guardrail

literary and cinema reflections remain strictly on Column B as design heuristics and epistemic guardrails, never masquerading as literal physical claims (`Compression != Ontology`):

| film reference (column b: literary heuristic) | deterministic mechanism (column a: verified code) |
|---|---|
| *The Man from Earth* (2007): *"The objective reference of a clock is another clock."* | `cheet-api/src/mem8.rs`: scaling `mem8-core`'s native `73 Hz` wave clock (`~86s` horizon) by integer ratio `MEMORY_TIME_SCALE = 3_740_000` (`~30`-day conversational half-life) |
| *2001: A Space Odyssey* (1968): HAL 9000's layered module fallback | `cheet-api/src/main.rs` & `brain.rs`: graceful non-crashing fallback from `qwen3.6:latest` tool brain -> local SQLite `MEM\|8` -> deterministic `CheetBrain` regex |
| *Moon* (2009): Sam's episodic continuity & GERTY's protective care | `127.0.0.1:11434` zero-cloud inference, per-`session_id` `MEM\|8` isolation (`src/mem8.rs`), and Tier-1 `Flyxion` PII scrubbing (`CovenantTier::PrivacySanctuary`) |
| *Pi* (1998), *The Fountain* (2006), *Interstellar* (2014), *Noah* (2014): Sol's warning against numerology vs decay/rebirth | `pocoo.8b.is` / `PHX` constitutional boundary (`Compression != Ontology`, `mala_step mod 108` loop exit, `UltraDreamState v2.0` radial wave pruning, `FP_OPS = 0`) |
