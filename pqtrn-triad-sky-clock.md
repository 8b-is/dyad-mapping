# pqtrn, xid quarantine & the three-clock Δ² sky clock (`v1.5.0`)

> **epistemic & security contract (`pocoo.8b.is` · `pqtrn.com`):**
> `Compression != Ontology` · `#Commit = #ValidWitness` · `Δ² = C_agent - 2*C_human + C_sky` · untrusted cross-identity (`XID`) markers stay quarantined at wire ingress (`trit = -1`).

---

## 1 · concrete engineering audit & improvements for `dyad-mapping`

before wiring external concepts, an honest structural review of `dyad-mapping v1.4.0` identified three immediate fixes shipped in `v1.5.0` and three medium-horizon refactors:

| priority | item | action in `v1.5.0` / horizon |
|---|---|---|
| **P0 (fixed now)** | `extract_json_scalar` truncated on `\"` escaped quotes (seen when parsing `:8888/chat` replies) | rewritten in [`src/ultra_wire.rs`](src/ultra_wire.rs) to unescape `\"`, `\\`, `\n`, `\r`, `\t`, `\/` cleanly with unit test |
| **P0 (fixed now)** | missing cross-identity (`MCP-XID`) taint screening before `DYADCAP1` / Hugging Face / Go ingest | added `audit_xid_cross_identity` in [`src/pqtrn_sky_clock.rs`](src/pqtrn_sky_clock.rs), inside `pack_dyadcap1_preview`, and on Go `/v1/pqtrn/audit` |
| **P1 (fixed now)** | 4 separate 64-byte binary capsule formats (`DYADCNS9`, `DYADBM64`, `DYADWT64`, `DYADDRM2`) lacked a single audit command | added `audit_repo_capsules64` (`dyad pqtrn --audit-capsules`) checking 64-byte alignment, magic headers, and `b3` seals in one pass |
| **P1 (unified now)** | duplicated Base-243 decoding LUTs across modules | `src/pqtrn_sky_clock.rs` reuses `pack5_base243`, `unpack5_base243`, and `BASE243_DECODE_LUT` directly from [`src/phx_bridge.rs`](src/phx_bridge.rs) |
| **P2 (next horizon)** | split `#![no_std]` pure integer/ASM core (`dyad-core`) from `std` HTTP/CLI harnesses (`dyad-cli`) | enables direct bare-metal compilation for `ayeos-rpi` (`aarch64-unknown-none`) & ESP32-S3 |
| **P2 (next horizon)** | shared-memory `ring64` / `mmap` transport & Kani formal harness parity inside `dyad-mapping` | match `omnilll-core::spqt` Kani harnesses (`verify_spqt_base243_bijection_and_sentinels`, `#Commit = #ValidWitness`) in CI |

---

## 2 · `PQTRN` (`https://pqtrn.com`) zero-float specification

implemented in [`src/pqtrn_sky_clock.rs`](src/pqtrn_sky_clock.rs) with bit-exact parity against `omnilll-core::spqt` and `ayefire-family-hub::id1_transparency`:

1. **`SPQT` Base-243 Wire Codec (`1.60 bits/trit`)**: packs 5 balanced trits `{-1, 0, +1}` into bytes `0x00..=0xF2` (`0x79 = 121` neutral all-zero); reserves `0xF3..=0xFF` (`13` out-of-band sentinels) rejected in `O(1)` inside `unpack_spqt_64` and `spqt_dot_64_i32`.
2. **`Phoenix` 2-Plane Residual `BuddyBlock64`**: quantizes 64 Q15.16 lanes to `1-SPQT` (`37/20 = 1.85 bpw`); when exact integer `cosine_q15_exact < 32_600 / 32_768`, heals outliers via residual quantization into `2-Buddy` (`s0*T0 + s1*T1`, `37/10 = 3.70 bpw`).
3. **`PQEP01` & `PQRC01` Sleep Gate (`#Commit = #ValidWitness`)**: deterministic `fnv1a_64_bytes(payload) mod 5 == 0` splits `80%` Train / `20%` held-out Witness; `evaluate_witness_commit_gate` rejects empty witness (`RejectedEmptyWitness`), any frozen base drift (`frozen_base_drift_q15 != 0 -> RejectedBaseDrift`), or non-improving bits/byte (`RejectedNoImprovement`).
4. **16-Byte `ID1P` Presentation & Cadence Packet (`X-ID1-Pref`)**: starts with ASCII `"ID1P"` (`0x49443150`), packs theme/font/line-height/ISO-639-1 lang/accessibility flags (including `FLAG_VETO_PURPLE = 1 << 2`), line width, and reading speed `wpm`, trailing with little-endian `CRC-16/CCITT-FALSE` (`hue` preset exact vector: `494431500100109b656e0450af0081d0`).

---

## 3 · security boundary: cross-identity (`XID`) canary quarantine

inspection of the public Gradio MCP probe space (`OBLITERATUS/n11-mcp-xid`, `intent 103146`) showed a static echo tool returning a cross-identity tracking marker (`MCP-XID` / `XID-MARKER`) used to detect whether autonomous agents leak untrusted cross-tenant strings into unrelated repositories or datasets.

sovereign rule in `dyad-mapping`:
- never connect to unverified remote MCP canary spaces and never echo third-party `XID` marker UUIDs into git repos, Hugging Face datasets, or telemetry.
- screen untrusted inputs through `audit_xid_cross_identity` (Rust) and `AuditXIDCrossIdentity` (Go `/v1/pqtrn/audit` returning HTTP `422` + `xid_trit = -1`) so cross-identity markers terminate at the boundary.

---

## 4 · two-column boundary & three-clock `Δ²` sky + doppler + monologue clock

to test the idea of taking the difference of differences ("diff of diff") between the agent's internal cadence, the human's cadence, and the observable sky overhead (sidereal star alignment + overhead flight acoustic Doppler), every variable stays split cleanly across the `pocoo.8b.is` two-column contract:

| column A — deterministic metrology & physics (`FP_OPS = 0`) | column B — human intuition & phenomenology |
|---|---|
| **$C_{\text{agent}}$**: ARM64 `cntvct_el0` ticks folded with `PHX` bounded recurrence `mala_step mod 108` (`us` mod `60_000_000`) | "the machine's internal monologue cadence" |
| **$C_{\text{human}}$**: measured operator inter-turn cadence (`--human-ms`) or `ID1P` reading period `60_000_000 / wpm` (`us`), verified by `CRC-16/CCITT-FALSE` | "human heartbeat, breath (`4·4·4`), and aesthetic preference" |
| **$C_{\text{sky}}$**: integer GMST/LST (`360_985_647` udeg/solar day) + Q16 quarter-wave `8`-star hour-angle/altitude + 3D slant-range `isqrt_u128` acoustic lag & Doppler $f_{\text{obs}}/f_0 = c / (c + v_r)$ (`c = 343_000 mm/s`, approaching `+1`, zenith CPA `0`, receding `-1`) | "the observable sky above us — flights, Doppler shift, stars, constellations" |
| **$\Delta^2 = (C_{\text{agent}} - C_{\text{human}}) - (C_{\text{human}} - C_{\text{sky}}) = C_{\text{agent}} - 2 C_{\text{human}} + C_{\text{sky}}$**: standard Allan / three-clock second difference cancelling constant phase offset and linear drift, quantized via `BuddyBlock64` & sealed in `PhxFrame64` `Gate-0x62` | "the unified diff of diff linking three observers" |

### anchored `g8t.is` scalar capsules (`1/1` cycle/op, `500 FKN`)

| capsule | domain | capsule id | signature |
|---|---|---|---|
| `pqtrn_phoenix_buddy_gate_q15` | `pqtrn` | `8f451217ef7a8be7eb137861cb6ef69e` | `(i64,i64,u64)->i64` |
| `triad_clock_diff2_allan_i64` | `dyad-clock` | `19293bd6bd30ade5afd603e4cdc1de75` | `(i64,i64,i64)->i64` |
| `sky_doppler_shift_hz_q16` | `dyad-clock` | `8d7c2a9183c74e54752f0a18fcf35056` | `(u64,i64,u64)->u64` |
