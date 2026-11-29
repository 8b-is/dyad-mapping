# session-025 summary — `2026-11-29`

- **version**: `dyad-mapping v1.5.0`
- **theme**: `PQTRN` (`pqtrn.com`), `dyad-mapping` hardening & escaped-quote JSON fix, `XID` cross-identity canary quarantine, and Three-Clock `Δ²` (Agent + Human `ID1P` + Sidereal Sky & Acoustic Flight Doppler)

## acts
1. **act 1 — audit & security hardening**: fixed `extract_json_scalar` escaped-quote truncation in [`src/ultra_wire.rs`](src/ultra_wire.rs), added `audit_repo_capsules64` unified 64B header verification, and quarantined untrusted `MCP-XID` canary probes via `audit_xid_cross_identity` (`trit = -1`, HTTP `422`) without echoing raw third-party markers.
2. **act 2 — `PQTRN` zero-float core & `g8t.is` anchors**: anchored `3` `g8t.is` scalar capsules (`8f451217ef7a8be7eb137861cb6ef69e`, `19293bd6bd30ade5afd603e4cdc1de75`, `8d7c2a9183c74e54752f0a18fcf35056`, `1/1` cycle/op each) and implemented `SPQT` Base-243, `Phoenix 2-Buddy`, `PQEP01`/`PQRC01` (`#Commit = #ValidWitness`), and `16`-byte `ID1P` (`CRC-16/CCITT-FALSE`) in [`src/pqtrn_sky_clock.rs`](src/pqtrn_sky_clock.rs).
3. **act 3 — three-clock `Δ²` sky + doppler + monologue engine**: shipped `dyad pqtrn`, `dyad clock`, Go `:9120/v1/clock/triad` + `:9120/v1/pqtrn/audit` (`X-ID1-Pref` header), ORPO pairs `40 -> 42`, and the `🕰️ Sky Δ² Clock + PQTRN` live readout in [`ultrawire-go/viz_glass.html`](ultrawire-go/viz_glass.html).

## brain state at end
- **version**: `1.5.0`
- **sessions**: `25`
- **essences**: `63` (`9 × 7` honeycomb)
- **repos**: `159` (`pqtrn` added alongside `8b-is` constellation)
- **patterns / findings**: `62` patterns / `161` findings
