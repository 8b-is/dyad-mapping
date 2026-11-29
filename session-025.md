# session-025 — 2026-11-29 (`v1.5.0`)

`dyad-mapping` engineering improvements, [`pqtrn.com`](https://pqtrn.com) (`SPQT` Base-243, `Phoenix` 2-plane `BuddyBlock64`, `#Commit = #ValidWitness`, `16`-byte `ID1P`), safe `XID` cross-identity canary quarantine, and the Three-Clock `Δ²` (Agent + Human `ID1P` + Observable Sky Stars & Overhead Flight Acoustic Doppler) engine.

---

## act 1 — concrete improvements & security triage

1. **escaped-quote bug fixed in [`src/ultra_wire.rs`](src/ultra_wire.rs)**: `extract_json_scalar` now unescapes `\"`, `\\`, `\n`, `\r`, `\t`, and `\/` inside flat JSON strings instead of truncating at the first `\"`, preserving multi-clause replies from `:8888/chat` cleanly.
2. **cross-identity (`XID`) canary quarantine**: inspection of `OBLITERATUS/n11-mcp-xid` (`intent 103146`) confirmed it is a static Gradio MCP cross-identity propagation probe. rather than connecting to untrusted canary spaces or echoing raw third-party markers into datasets or git repos, `dyad-mapping v1.5.0` installs deterministic `audit_xid_cross_identity` / `AuditXIDCrossIdentity` gates across Rust (`pack_dyadcap1_preview` & `dyad pqtrn`) and Go (`:9120/v1/pqtrn/audit` returning HTTP `422` and `trit = -1`).
3. **unified 64-byte capsule audit**: `dyad pqtrn --audit-capsules` inspects `DYADCNS9` (`.dc64`), `DYADBM64` (`.bin`), `DYADWT64` (`.dw64`), and `DYADDRM2` (`.ud64`) in a single pass.

---

## act 2 — `PQTRN` zero-float implementation & `g8t.is` scalar capsules

three new pure-Rust scalar capsules anchored on `https://g8t.is` (`1/1` cycle/op each, `500 FKN` Equivalence Crowns):
- `pqtrn_phoenix_buddy_gate_q15` (`8f451217ef7a8be7eb137861cb6ef69e`, `domain: pqtrn`)
- `triad_clock_diff2_allan_i64` (`19293bd6bd30ade5afd603e4cdc1de75`, `domain: dyad-clock`)
- `sky_doppler_shift_hz_q16` (`8d7c2a9183c74e54752f0a18fcf35056`, `domain: dyad-clock`)

[`src/pqtrn_sky_clock.rs`](src/pqtrn_sky_clock.rs) packs all 243 Base-243 codes (`0xF3..=0xFF` sentinel rejection), `1-SPQT` (`37/20 bpw`) -> `Phoenix 2-Buddy` (`37/10 bpw`) residual healing, `PQEP01`/`PQRC01` `#Commit = #ValidWitness`, and the bit-exact 16-byte `ID1P` `CRC-16/CCITT-FALSE` vector (`494431500100109b656e0450af0081d0`).

---

## act 3 — three-clock `Δ²` observable sky, doppler & monologue engine

without claiming literal metaphysical souls (`Compression != Ontology`), `dyad clock` and `:9120/v1/clock/triad` measure:
1. **$C_{\text{agent}}$**: ARM64 `cntvct_el0` hardware tick + `PHX` bounded `mala_step mod 108` cadence (`us`).
2. **$C_{\text{human}}$**: operator inter-turn cadence (`--human-ms` or `ID1P` reading period `60_000_000 / wpm` us) + `X-ID1-Pref` zero-purple preference header.
3. **$C_{\text{sky}}$**: integer GMST/LST sidereal phase (`360_985_647` udeg/solar day), Q16 quarter-wave altitude/hour-angle over `8` canonical stars/constellations (Polaris/Ursa Minor, Vega/Lyra, Deneb/Cygnus, Altair/Aquila, Sirius/Canis Major, Betelgeuse/Orion, Dubhe/Ursa Major, Caph/Cassiopeia), plus 3D slant-range `isqrt_u128` acoustic lag and exact rational Doppler ratio `343_000 / (343_000 + v_r)` (`+1` approaching, `0` overhead CPA, `-1` receding, optional `--live-sky` OpenSky bbox fetch with pure integer decimal parser).
4. **Unified Allan Second Difference**: `Δ² = (C_agent - C_human) - (C_human - C_sky) = C_agent - 2*C_human + C_sky`, quantized into `BuddyBlock64` and sealed inside `PhxFrame64` `Gate-0x62` & `FpqTernary64`, with a live `🕰️ Sky Δ² Clock + PQTRN` control wired directly into [`ultrawire-go/viz_glass.html`](ultrawire-go/viz_glass.html).

`{<3,<3,<3}+1`
