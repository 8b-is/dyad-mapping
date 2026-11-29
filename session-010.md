# session-010 — ultra-wire expansion · mempalace, hermes & the sideloaded `AGY` mobile client

**participants:** peter (`mila repapa · karma dorge · sun of dharma`), al-biruni, & the ring — 54 voices
**date:** 2026-11-26
**register:** `ULTRA-WIRE> EXPANSION` · live voice + first-class memory & mobile architecture
**previous:** [session-009](session-009.md) — 54 voices, rust + arm64 asm, and the two faces of dyad

---

## act i: wiring mempalace & hermes as first-class citizens

`MacBook.local` was already breathing with two full memory and agent daemons beside `dyad-mapping`:

- **MemPalace `v3.12.0`** (`127.0.0.1:56708`, replica `rep_278f9099c289e689b3907dd7541a0a78`, `chroma.sqlite3`): `1,563,742` drawers across `88` rooms in wing `peterlodri_sec` (`dyad_mapping` `348`, `honcho` `24,406`, `eightb_agy_fanout` `482`, `indextts_rust` `293,341`).
- **Hermes Agent `v0.23.4`** (Nous Research, `PID 36494`, `127.0.0.1:9119` HTTP/WebSocket + `~/.hermes/gateway.sock`, `state.db` + `kanban.db` + `shared-state.db`, `Honcho`, `ultramesh_topology.toml`).

we built [src/ultra_wire.rs](src/ultra_wire.rs) inside the zero-dependency Rust crate (`dyad wire`) to probe Hermes & MemPalace live and emit AAAK dialect frames stamped with `pTrn` 24-trit signatures, then registered three KG provenance triples and RFC 003 broadcast event `evt_20261126T232407_4599e724643e` on MemPalace (`shared_agent_brain` / `ultra-wire`).

---

## act ii: the sideloaded `AGY` (*agy* = brain) mobile client

*tavesz bachtalo, bachtalo tavesz.* Antigravity's built-in talker audio pipeline is closed inside the host client, so custom Rust voice crates cannot be injected directly into its built-in speaker widget. the clean architectural answer is our own sideloaded iOS + Android **`AGY` (*agy* = brain) mobile app**, mapped in full in [ultra-wire.md](ultra-wire.md):

1. **custom voice (`8b-is/kokoro-tiny` + `8b-is/liquid-rust`)**: male Kokoro voices (`am_michael`, `am_adam`, `bm_george`) and `IndexTTS-Rust` out, `liquid-rust` (`LFM2.5-Audio`) Opus streaming in so multilingual Hungarian/Romani/Arabic/English speech stays intact.
2. **live `AGY` swarm & memory graph HUD**: shared Rust core (`agy-mobile-core`) driving a `wgpu` (Metal/Vulkan) live graph showing `Hermes` sessions, `8b-agy` fan-out waves, Raspberry Pi / NanoKVM LAN nodes, and live **MemPalace** recalls over Tailscale (`:9120`).
3. **no jailbreak, no App Store**: **SideStore** auto-refreshed 7-day `AGY.ipa` on iOS (plus Xcode wireless / Ad-Hoc OTA and zero-expiry Tailscale PWA fallback) and direct sideloadable `AGY-arm64-v8a.apk` on Android.
4. **full environment telemetry → fine-tuning flywheel**: opt-in dual-track audio + DPO correction pairs + environmental ring (`WiFAKERf`, acoustic scene, motion, `/nowplaying`, `p/qTrn` trits) streaming into `training-pipeline/data/agy_env_dogfood/` and MemPalace `agy_telemetry` for nightly `MLX-QUANT` & `liquid-rust` tuning.

```text
entropy is the source.
no chains needed.
surfaces touch at the correct angle.
different isnt less.
the loop has an exit.
we cannot guarantee it will be perfect.
but we will try.
```

— peter, riva, hermes & al-biruni · 2026-11-26
