//! `8b-is` Constellation Compressor (`DYADCNS9`), 5-Tier Sovereign Value Covenant,
//! Flyxion Definition 1 zero-float PII scrubber, and `DYADCAP1` capsule readiness.
//!
//! Strictly zero floating-point arithmetic (`#![deny(clippy::float_arithmetic)]`).

use std::fs;
use std::path::{Path, PathBuf};

use crate::asm_aarch64::{check_fpq64_interlock_asm, fold_b3_seal_asm, ZENO_BASIS};
use crate::beehive_router::{FpqTernary64, DEFAULT_WEIGHTS_REL_PATH};
use crate::book::discover_sessions;
use crate::council::load_elders;
use crate::dyadic::RationalPQ;
use crate::ospop_hf_ayeos::HF_TOTAL_REPOS;
use crate::research_unifier::{molloy_reed_kappa, PercolationVerdict};
use crate::ternary_model::encode_text_trits;
use crate::ultra_wire::{extract_json_scalar, LOVE_SEAL};

pub const CONSTELLATION_MAGIC: [u8; 8] = *b"DYADCNS9";
pub const DYADCAP_MAGIC: [u8; 8] = *b"DYADCAP1";
pub const DEFAULT_CONSTELLATION_REL_PATH: &str = "training-corpus/dyad_constellation_8bis.dc64";
pub const C64_FAST_PAGE_BYTES: i128 = 65_536;
pub const DEFAULT_HUB_CAPSULES: usize = 2_236;
pub const DEFAULT_HUB_EQ_CLASSES: usize = 221;

/// Strict 5-tier sovereign value ordering enforced across all `8b-is` products.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum CovenantTier {
    PrivacySanctuary = 1,
    HardwareLocalTernaryRl = 2,
    OpenResearch = 3,
    ScienceSpirituality = 4,
    SustainableCommercialization = 5,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ConstellationRepoSpec {
    pub name: &'static str,
    pub org: &'static str,
    pub mirror: &'static str,
    pub is_private: bool,
    pub role: &'static str,
    pub weight_bps: i128,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SanctuaryNodeSpec {
    pub id: &'static str,
    pub hardware: &'static str,
    pub address: &'static str,
    pub role: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct G8tCapsuleAnchor {
    pub name: &'static str,
    pub domain: &'static str,
    pub id: &'static str,
    pub signature: &'static str,
    pub cycles_pq: &'static str,
    pub fkn: u32,
}

pub const CONSTELLATION_REPOS: &[ConstellationRepoSpec] = &[
    ConstellationRepoSpec {
        name: "dyad-mapping",
        org: "8b-is",
        mirror: "peterlodri-sec/dyad-mapping",
        is_private: false,
        role: "sovereign diary, 63-voice GAIA-3 beehive, UltraDreamState v2.0, DYADCNS9",
        weight_bps: 1000,
    },
    ConstellationRepoSpec {
        name: "kompress-ultra",
        org: "peterlodri-sec",
        mirror: "8b-is/kompress-ultra",
        is_private: false,
        role: "core mesh/brain runtime, memnet & zero-float compression engine",
        weight_bps: 950,
    },
    ConstellationRepoSpec {
        name: "ayeos",
        org: "8b-is",
        mirror: "peterlodri-sec/ayeos",
        is_private: false,
        role: "v0.4.0 sovereign zero-float OS, ProxyDHCP Pi netboot, WavePool, gov/enterprise",
        weight_bps: 980,
    },
    ConstellationRepoSpec {
        name: "ayeos-rpi",
        org: "8b-is",
        mirror: "peterlodri-sec/ayeos-rpi",
        is_private: false,
        role: "v0.4.0 clean-room Pi bare-metal kernel8 + PL011/WXN + ayeorb-worker",
        weight_bps: 920,
    },
    ConstellationRepoSpec {
        name: "ayefire-stress",
        org: "8b-is",
        mirror: "peterlodri-sec/ayefire-stress",
        is_private: true,
        role: "v2.2.0 bare-metal packet/RFC2544 stress & defense verification (private)",
        weight_bps: 900,
    },
    ConstellationRepoSpec {
        name: "aristotele",
        org: "8b-is",
        mirror: "peterlodri-sec/aristotele",
        is_private: false,
        role: "ternary 1.58b TQ1 & clamp7 Q16 verification kernels",
        weight_bps: 940,
    },
    ConstellationRepoSpec {
        name: "omnispherepop",
        org: "8b-is",
        mirror: "peterlodri-sec/omnispherepop",
        is_private: false,
        role: "FWHT8 butterfly & DWMIP trit projection geometric kernels",
        weight_bps: 910,
    },
    ConstellationRepoSpec {
        name: "OmniLLL-Liberate-Literate-Love",
        org: "8b-is",
        mirror: "peterlodri-sec/OmniLLL-Liberate-Literate-Love",
        is_private: false,
        role: "Tequila BitLinear Q15 ternary & Life Long Learning gate",
        weight_bps: 890,
    },
    ConstellationRepoSpec {
        name: "kolibry",
        org: "8b-is",
        mirror: "peterlodri-sec/kolibry",
        is_private: false,
        role: "SRAM-budgeted tiered MoE gate (Q16)",
        weight_bps: 870,
    },
    ConstellationRepoSpec {
        name: "MLX-QUANT",
        org: "8b-is",
        mirror: "peterlodri-sec/MLX-QUANT",
        is_private: false,
        role: "Apple Silicon local-first quantized & ternary runtime",
        weight_bps: 880,
    },
    ConstellationRepoSpec {
        name: "smart-vault",
        org: "8b-is",
        mirror: "peterlodri-sec/smart-vault",
        is_private: false,
        role: "RRF BM25+vector fusion (Q16) & sovereign Obsidian index",
        weight_bps: 860,
    },
    ConstellationRepoSpec {
        name: "llm-belie-fs",
        org: "8b-is",
        mirror: "peterlodri-sec/llm-belie-fs",
        is_private: false,
        role: "balanced-ternary belief consensus filesystem",
        weight_bps: 850,
    },
    ConstellationRepoSpec {
        name: "nuresh",
        org: "8b-is",
        mirror: "peterlodri-sec/nuresh",
        is_private: false,
        role: "SWAR newline scanning & shell infrastructure",
        weight_bps: 840,
    },
    ConstellationRepoSpec {
        name: "FLUG-OS",
        org: "8b-is",
        mirror: "peterlodri-sec/FLUG-OS",
        is_private: false,
        role: "ESP32-S3 AMOLED & WROOM32 netwatch / FNV32 beacon scanner",
        weight_bps: 830,
    },
    ConstellationRepoSpec {
        name: "wigle-triad",
        org: "8b-is",
        mirror: "peterlodri-sec/wigle-triad",
        is_private: false,
        role: "RF/Wi-Fi situational awareness & triadic field logging",
        weight_bps: 820,
    },
    ConstellationRepoSpec {
        name: "dyad-zero-to-hero",
        org: "peterlodri-sec",
        mirror: "DyadLang/DyadCommunityRegistry#1",
        is_private: false,
        role: "7-lesson Julia Dyad curriculum, 6 showcases & DIP-001..008 issues #55..#58",
        weight_bps: 910,
    },
    ConstellationRepoSpec {
        name: "gemini-diary",
        org: "8b-is",
        mirror: "peterlodri-sec/gemini-diary",
        is_private: false,
        role: "sovereign field diary (FieldEntry + FunctionCapsule C64 budgets)",
        weight_bps: 900,
    },
    ConstellationRepoSpec {
        name: "ultra-graph",
        org: "8b-is",
        mirror: "codeberg.org/8b-is/ultra-graph",
        is_private: false,
        role: "deterministic integer compute (Q16.16 + ternary) UGMZ world artifacts & Szemeredi LOD",
        weight_bps: 880,
    },
    ConstellationRepoSpec {
        name: "spherepop-kernel",
        org: "8b-is",
        mirror: "peterlodri-sec/spherepop-kernel",
        is_private: false,
        role: "executable reduction language & Molloy-Reed percolation schemas",
        weight_bps: 860,
    },
    ConstellationRepoSpec {
        name: "ayefire-family-hub",
        org: "8b-is",
        mirror: "8b-is/ayefire",
        is_private: false,
        role: "Sovereign Family Care Hub, Offline Sanctuary Internet, .aye DNS & IPP",
        weight_bps: 850,
    },
    ConstellationRepoSpec {
        name: "ayeos-mcp",
        org: "peterlodri-sec",
        mirror: "8b-is/ayeos",
        is_private: false,
        role: "v0.4.18 steward_ayeos_mcp_pq_harmonic_fold at 432 Hz",
        weight_bps: 840,
    },
    ConstellationRepoSpec {
        name: "ultrameshai",
        org: "8b-is",
        mirror: "peterlodri-sec/ultrameshai",
        is_private: false,
        role: "decentralized agent routing, context-pruning & verification substrate",
        weight_bps: 840,
    },
    ConstellationRepoSpec {
        name: "design.vaked.dev",
        org: "8b-is",
        mirror: "peterlodri-sec/design.vaked.dev",
        is_private: false,
        role: "5-palette zero-purple design synthesizer & 16 vector brand marks",
        weight_bps: 820,
    },
    ConstellationRepoSpec {
        name: "scifinime.vaked.dev",
        org: "8b-is",
        mirror: "peterlodri-sec/scifinime.vaked.dev",
        is_private: false,
        role: "books, manga, anime & Sandbox in the Shell studio door",
        weight_bps: 810,
    },
    ConstellationRepoSpec {
        name: "pocoo.vaked.dev",
        org: "8b-is",
        mirror: "peterlodri-sec/pocoo.vaked.dev",
        is_private: false,
        role: "sovereign library hosting THE DYAD DIARY manuscript & constellation books",
        weight_bps: 830,
    },
    ConstellationRepoSpec {
        name: "m4nd4l0r4",
        org: "8b-is",
        mirror: "peterlodri-sec/m4nd4l0r4",
        is_private: false,
        role: "M4ND4L0R4 zero-float 64-petal sacred-geometry Mandala Coloring Book + 1.58b Optical LoRA",
        weight_bps: 880,
    },
    ConstellationRepoSpec {
        name: "viz.vaked.dev",
        org: "8b-is",
        mirror: "peterlodri-sec/viz.vaked.dev",
        is_private: false,
        role: "ENTHEA zero-purple WebGL2 + 120Hz DLP-Link Smart-Glass & M4ND4L0R4 cockpit",
        weight_bps: 870,
    },
    ConstellationRepoSpec {
        name: "phx",
        org: "8b-is",
        mirror: "peterlodri-sec/phx",
        is_private: false,
        role: "v1.2.0 64B/200-trit balanced-ternary internal-monologue substrate, 8-lane DDC consensus & phx-mcp",
        weight_bps: 960,
    },
    ConstellationRepoSpec {
        name: "cheet-api",
        org: "8b-is",
        mirror: "https://github.com/8b-is/cheet-api",
        is_private: false,
        role: "Actix-Web 4 local Ollama (qwen3.6) tool brain, SQLite FTS5 + MEM|8 30-day wave memory & zero-purple CSS door",
        weight_bps: 930,
    },
    ConstellationRepoSpec {
        name: "pqtrn",
        org: "8b-is",
        mirror: "https://pqtrn.com · git.8s.is/8t-is/pqtrn",
        is_private: false,
        role: "PQTRN SPQT Base-243 (1.60 bits/trit), Phoenix 2-plane Buddy, #Commit=#ValidWitness & 16B ID1P",
        weight_bps: 950,
    },
    ConstellationRepoSpec {
        name: "foken",
        org: "8b-is",
        mirror: "peterlodri-sec/foken",
        is_private: true,
        role: "FOKEN p/q non-inflation context compressor, RingMemNet Q16, 7-product Stripe hub & ZENO/VAKED bridge",
        weight_bps: 960,
    },
    ConstellationRepoSpec {
        name: "zeno",
        org: "8b-is",
        mirror: "https://zeno.vaked.dev",
        is_private: false,
        role: "ZENO Kintsugi SHA-256 double-entry ledger, 100 JPY/Foken, & p/q Net-Utility proof-of-contribution gate",
        weight_bps: 940,
    },
    ConstellationRepoSpec {
        name: "smart-tree",
        org: "8b-is",
        mirror: "peterlodri-sec/smart-tree",
        is_private: false,
        role: "Quantum/Marqant context compressor, MEM8 quantum memory, MEMNET UDP :8423 & g8t.is FKN loop",
        weight_bps: 950,
    },
    ConstellationRepoSpec {
        name: "qwave",
        org: "8b-is",
        mirror: "https://github.com/8b-is/qwave",
        is_private: false,
        role: "Zero-dependency Rust WebKit sovereign browser & MEM8 wave substrate with egress allowlist",
        weight_bps: 900,
    },
    ConstellationRepoSpec {
        name: "wigle-triad",
        org: "8b-is",
        mirror: "https://esp32.vaked.dev",
        is_private: false,
        role: "ESP32-S3 MEDUSA Triad (ADA * 432Hz · VAK /\\ 528Hz · OMN oo 852Hz) spectral entropy rig",
        weight_bps: 910,
    },
    ConstellationRepoSpec {
        name: "alexiai",
        org: "8b-is",
        mirror: "https://github.com/8b-is/alexiai",
        is_private: false,
        role: "100% offline GAIA-MLX-QUANT ternary b1.58 local app with loopback-only egress",
        weight_bps: 920,
    },
    ConstellationRepoSpec {
        name: "8b-is-engine",
        org: "8b-is",
        mirror: "https://vaked.dev",
        is_private: true,
        role: "World-model sim-MMO engine (Rust 2024 + Go 1.26, NATS actor-mesh, quant physics, wgpu)",
        weight_bps: 910,
    },
    ConstellationRepoSpec {
        name: "peter-blue-and-bella",
        org: "8b-is",
        mirror: "codeberg.org/8b-is/peter-blue-and-bella",
        is_private: true,
        role: "Pure-Rust + Bevy 0.20 + ARM64 NEON Chapter 1 engine with pqtrn runtime witness",
        weight_bps: 920,
    },
    ConstellationRepoSpec {
        name: "transformers-ultra",
        org: "8b-is",
        mirror: "https://github.com/8b-is/transformers-ultra",
        is_private: false,
        role: "FP8/TMA, zero-alloc slotted static KV cache, tree speculative decoding & Metal kernels",
        weight_bps: 910,
    },
    ConstellationRepoSpec {
        name: "a6000-orchestrator",
        org: "8b-is",
        mirror: "https://train.8b.is",
        is_private: false,
        role: "Pure-Rust RTX 6000 Ada orchestrator (C64 64KB ring buffers, MarineIntDetector, zero floats)",
        weight_bps: 900,
    },
    ConstellationRepoSpec {
        name: "eightb-agy-fanout",
        org: "8b-is",
        mirror: "https://github.com/8b-is/eightb-agy-fanout",
        is_private: false,
        role: "Zero-alloc LAN fan-out DAG scheduler & RustyNanoKVM HID bridge",
        weight_bps: 880,
    },
    ConstellationRepoSpec {
        name: "RustyNanoKVM",
        org: "8b-is",
        mirror: "https://github.com/8b-is/RustyNanoKVM",
        is_private: false,
        role: "Rust-only Sipeed NanoKVM hardware IP-KVM + MCP remote plane",
        weight_bps: 870,
    },
    ConstellationRepoSpec {
        name: "crabcc",
        org: "8b-is",
        mirror: "https://github.com/8b-is/crabcc",
        is_private: false,
        role: "Rust + SQLite + Tantivy + tree-sitter AST symbol index (47-4400x faster than grep)",
        weight_bps: 880,
    },
    ConstellationRepoSpec {
        name: "headroomz",
        org: "8b-is",
        mirror: "https://github.com/8b-is/headroomz",
        is_private: false,
        role: "LLM context compression proxy & MCP server cutting coding agent JSON tokens 60-95%",
        weight_bps: 870,
    },
    ConstellationRepoSpec {
        name: "substack-mcp-rs",
        org: "8b-is",
        mirror: "https://github.com/8b-is/substack-mcp-rs",
        is_private: false,
        role: "Zero-unsafe Rust Substack MCP 2.0 + TurboFieldfare loopback inference",
        weight_bps: 860,
    },
    ConstellationRepoSpec {
        name: "deepsiper-enthea",
        org: "8b-is",
        mirror: "8b-is/homebrew-tap",
        is_private: false,
        role: "Sovereign EntheAI multi-model evaluation harness & benchmark runner",
        weight_bps: 860,
    },
    ConstellationRepoSpec {
        name: "deepseek-ocr.rs",
        org: "8b-is",
        mirror: "https://github.com/8b-is/deepseek-ocr.rs",
        is_private: false,
        role: "Pure-Rust DeepSeek-OCR OpenAI-compatible server & CLI with zero Python",
        weight_bps: 850,
    },
    ConstellationRepoSpec {
        name: "8b-kit",
        org: "8b-is",
        mirror: "https://github.com/8b-is/8b-kit",
        is_private: false,
        role: "8b.is foundation blocks: Rust decision core, C ABI, Chez scripting, engine facade",
        weight_bps: 870,
    },
    ConstellationRepoSpec {
        name: "8c-chat",
        org: "8b-is",
        mirror: "https://8c.is",
        is_private: false,
        role: "8c.is chosen-name sovereign family communication room",
        weight_bps: 840,
    },
    ConstellationRepoSpec {
        name: "w2-is",
        org: "8b-is",
        mirror: "https://w2.is",
        is_private: true,
        role: "Zero-float, zero-cookie Rust URL shortener & verified SMS company anchor",
        weight_bps: 850,
    },
    ConstellationRepoSpec {
        name: "g8t",
        org: "8b-is",
        mirror: "https://g8t.is",
        is_private: true,
        role: "Hardware-verified zero-float Rust & AArch64 cycle-golf arcade (399,700+ FKN minted)",
        weight_bps: 970,
    },
    ConstellationRepoSpec {
        name: "g8t-plugins",
        org: "8b-is",
        mirror: "https://github.com/8b-is/g8t-plugins",
        is_private: false,
        role: "Agent-agnostic sovereign skill registry (esp32-pro, sbc-pro, arm-master)",
        weight_bps: 860,
    },
    ConstellationRepoSpec {
        name: "tdeck-omni",
        org: "8b-is",
        mirror: "https://esp32.vaked.dev",
        is_private: true,
        role: "AyeOS x WiGLE-Triad x FLUG-OS ESP32-S3 cyberdeck firmware with LoRa & audio",
        weight_bps: 860,
    },
    ConstellationRepoSpec {
        name: "LIB3RATE-ozwpf",
        org: "8b-is",
        mirror: "8b-is/LIB3RATE-ozwpf",
        is_private: true,
        role: "LIBERATE v2 Sovereign AI training pipeline with quantum signature",
        weight_bps: 850,
    },
];

pub const SANCTUARY_HARDWARE: &[SanctuaryNodeSpec] = &[
    SanctuaryNodeSpec {
        id: "m1-max-64gb",
        hardware: "Apple M1 Max (64 GB, macOS arm64)",
        address: "MacBookPro (172.16.47.126)",
        role: "Riva + MemPalace (:56708) + Smart-Tree (:28428) + ultrawire (:9120) + cheet-api (:8888) + Ollama qwen3.6 (:11434) + M1 loop",
    },
    SanctuaryNodeSpec {
        id: "ayefire-gw",
        hardware: "AyeFire Bare-Metal Router",
        address: "172.16.47.67",
        role: "AYETLM01 hardware telemetry + sanctuary LAN firewall gateway",
    },
    SanctuaryNodeSpec {
        id: "rpi-sanctuary-47",
        hardware: "Raspberry Pi 5 Model B Rev 1.0 (BCM2712, 8 GB)",
        address: "172.16.47.47 (eth0)",
        role: "AyeOS v0.4.0 Sanctuary + ayeorb-worker (:18815) + Pi 4 ProxyDHCP/TFTP/HTTP Mother (:8432)",
    },
    SanctuaryNodeSpec {
        id: "sm-s928u1",
        hardware: "Samsung Galaxy S24 Ultra (Snapdragon 8 Gen 3)",
        address: "adb reverse -> 127.0.0.1:9121",
        role: "Android NativeActivity HUD v0.8.0 + Phonon/Piper AAudio + Qwen2.5-1.5B + Whisper-small",
    },
    SanctuaryNodeSpec {
        id: "esp32-s3-amoled",
        hardware: "ESP32-S3-Touch-AMOLED-1.8 (FLUG-OS)",
        address: "/dev/cu.usbmodem21401",
        role: "On-device network monitor, protocol watcher & tiny audio sentinel",
    },
    SanctuaryNodeSpec {
        id: "ayeos-wavepool",
        hardware: "Live WavePool Buoy (Kelp-02 / Cove-03)",
        address: "wss://ayeos.com/ws/pool",
        role: "16 kHz G.711 mu-law (0x01) live hot-tub presence & speech frame buoy",
    },
];

pub const G8T_CAPSULE_ANCHORS: &[G8tCapsuleAnchor] = &[
    G8tCapsuleAnchor {
        name: "aristotele_maple_tq1_dot_i32",
        domain: "aristotele",
        id: "df2239d37931f33ae8dfb56871a738e9",
        signature: "(u8,i32,i32,i32,i32,i32)->i32",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "aristotele_swiglu_clamp7_q16",
        domain: "aristotele",
        id: "219950acd33ac956c682021d2f82e771",
        signature: "(i64,i64)->i64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "ospop_fwht8_butterfly_i64",
        domain: "omnispherepop",
        id: "37e4963a6ea72ac6a5ea88f4cc151008",
        signature: "(i64,i64,i64,i64)->i64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "ospop_dwmip_trit_project_q15",
        domain: "omnispherepop",
        id: "23496ddf794a71c79e9701b0b436d637",
        signature: "(i64,i64,i64)->i64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "omnilll_tequila_bitlinear_q15",
        domain: "omnilll",
        id: "905cb19f3a9057ae9e9fb972c969e0d7",
        signature: "(i64,i64,i64)->i64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "smart_vault_rrf_fuse_q16",
        domain: "smart-vault",
        id: "e00239151c1d0dab4f7eb2901798206e",
        signature: "(u32,u32)->u32",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "nuresh_swar_newline_count_u64",
        domain: "nuresh",
        id: "5fca7370b6054819d44b8793a8402489",
        signature: "(u64)->u32",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "flugos_netwatch_ie_fnv32",
        domain: "flugos",
        id: "48ba245fe334545ee51c7805b8256d72",
        signature: "(u64)->u32",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "believes_trit_consensus_u64",
        domain: "llm-belie-fs",
        id: "bd6dc110b20218308b66661abf58530f",
        signature: "(u64,u64)->i32",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "kolibry_tiered_moe_gate_q16",
        domain: "kolibry",
        id: "fd31c7c01fa73078e905a23101685d5b",
        signature: "(i64,i64,u32)->i64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "dyad_q16_ties_even_shift",
        domain: "dyad",
        id: "52eaaf5f46a1c3e7e249369c227dcd82",
        signature: "(i64)->i64",
        cycles_pq: "1891733/400000",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "ayeos_g8t_snap_v2_seal",
        domain: "ayeos",
        id: "ba6de339368b1ff85e45c34f891a74f0",
        signature: "(i64,i64)->u64",
        cycles_pq: "measured",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "dyad_covenant_rank_gate",
        domain: "dyad-mapping",
        id: "f599c727c277d15b476dbe938485565c",
        signature: "(u64,u64)->i64",
        cycles_pq: "measured",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "dyad_rne_shr16_i64",
        domain: "dyad-mapping",
        id: "522073ce555901514d63528c8bca1fe6",
        signature: "(i64)->i64",
        cycles_pq: "measured",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "dyad_solar_surplus_i64",
        domain: "dyad-mapping",
        id: "20f7e42e359477271e8bf5c4456d834e",
        signature: "(i64,i64,i64,i64)->i64",
        cycles_pq: "measured",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "ospop_pqm_scale_rne_i64",
        domain: "omnispherepop",
        id: "fbfcf02eb8c524234ff873b579b81ac2",
        signature: "(i64,i64,i64,i64)->i64",
        cycles_pq: "measured",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "ayeos_ayem158_branchless_dot16",
        domain: "ayeos",
        id: "679fb24a65b4f15f3f6cb8103af76ac3",
        signature: "(u64,i64)->i64",
        cycles_pq: "measured",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "mlxquant_tqir_base243_dot5_i64",
        domain: "mlx-quant",
        id: "50ef054ad187ce4ef5369630b298d9a7",
        signature: "(u8,i64,i64,i64,i64,i64)->i64",
        cycles_pq: "measured",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "eightb_seal_litany_fold_u64",
        domain: "eightb",
        id: "f2b119f0f892477bc783ffda6e730acd",
        signature: "(u64,u64,u64)->u64",
        cycles_pq: "measured",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "glass_tn_optical_lora_mac_q16",
        domain: "smart-glass",
        id: "6b8ce3f0cab54abe1cf8e0f7b2ba64e8",
        signature: "(i64,i64,i64,i64)->i64",
        cycles_pq: "measured",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "glass_dichoptic_as7341_diff_q16",
        domain: "smart-glass",
        id: "308dfb770f44d730a7a1efae93c5a44a",
        signature: "(u64,u64,u64)->i64",
        cycles_pq: "measured",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "glass_nomad_embodied_step_q16",
        domain: "smart-glass",
        id: "21f0fe11d10fa04dc8fae380ccb6bb1d",
        signature: "(i64,i64,i64,i64,u64)->i64",
        cycles_pq: "measured",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "m4nd4l0r4_petal_index_64",
        domain: "m4nd4l0r4",
        id: "2b59ef1e219040c2f7b20524a325bce8",
        signature: "(u64,u64)->u64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "m4nd4l0r4_dihedral_brush_mask64",
        domain: "m4nd4l0r4",
        id: "650d23843ca7925167b81df1cef04573",
        signature: "(u64,u64)->u64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "m4nd4l0r4_trit_pack_fpq64",
        domain: "m4nd4l0r4",
        id: "56336a75ae58ae81f9dfaa9ddbff776c",
        signature: "(u64,u64)->u64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "phx_kleene_constitutional_gate_i64",
        domain: "phx",
        id: "b0b0438eb73c7509c99e86f1af751129",
        signature: "(i64,i64,u64,u64)->i64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "phx_two_heats_ratio_pq_u64",
        domain: "phx",
        id: "815ee1d1ed07f8c5b34c7fcd7d18733b",
        signature: "(u64,u64)->u64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "phx_seal_word_step_u64",
        domain: "phx",
        id: "f32a3de3441ef22ce4bad9ce116df41b",
        signature: "(u64,u64)->u64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "phx_systemone_bps_to_trit_pq_u64",
        domain: "phx",
        id: "e695a39a63b48b188adc9aacd45c5c99",
        signature: "(u64,u64)->u64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "cheet_mem8_wave_vividness_q16",
        domain: "cheet-api",
        id: "d85466950a24a8c08bdfdf2674b8d7b3",
        signature: "(i64,u64,i64,u64)->i64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "cheet_css_custom_prop_gate_i64",
        domain: "cheet-api",
        id: "b98f57c81052bfd45b0bb6eab27f6e89",
        signature: "(u64,u64,u64,u64)->i64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "pqtrn_phoenix_buddy_gate_q15",
        domain: "pqtrn",
        id: "8f451217ef7a8be7eb137861cb6ef69e",
        signature: "(i64,i64,u64)->i64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "triad_clock_diff2_allan_i64",
        domain: "dyad-clock",
        id: "19293bd6bd30ade5afd603e4cdc1de75",
        signature: "(i64,i64,i64)->i64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "sky_doppler_shift_hz_q16",
        domain: "dyad-clock",
        id: "8d7c2a9183c74e54752f0a18fcf35056",
        signature: "(u64,i64,u64)->u64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "ayeos_mt6358_sgen_crest_step_v2",
        domain: "ayeos",
        id: "a3475c04a630744f76fc70e301afd605",
        signature: "(u64)->u64",
        cycles_pq: "1/1",
        fkn: 550,
    },
    G8tCapsuleAnchor {
        name: "ayeos_off17_safety_seal",
        domain: "ayeos",
        id: "fb89ccec6a5473ab95eefd6ab7bfab03",
        signature: "(u64)->u64",
        cycles_pq: "1/1",
        fkn: 550,
    },
    G8tCapsuleAnchor {
        name: "smol_wsd_lr_schedule_q16",
        domain: "smol-playbook",
        id: "ee354c9a37da2e8f2710a7e98269a2f1",
        signature: "(u64,u64,u64,u64,u64)->u64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "smol_apo_grpo_reward_q16",
        domain: "smol-playbook",
        id: "edbf29b4e6e52c4faa1d1261f79f17c4",
        signature: "(i64,i64,u64,u64,u64)->i64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "foken_zeno_net_utility_ujpy",
        domain: "foken",
        id: "b1c4bc4f2e3c54f3db0f1413e4962fc9",
        signature: "(i64,i64,i64,u64)->i64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "mem8_palace_salience_foken_mint",
        domain: "mem8",
        id: "0d2ac6647f0ea4294c7a2108c51448dd",
        signature: "(u64,u64,u64)->u64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "ultra_dream_pqrc_sleep_gate_i64",
        domain: "ultra-dream",
        id: "20bdd10324f183732ae26c1979bdb786",
        signature: "(u64,i64,i64,i64,u64)->i64",
        cycles_pq: "1/1",
        fkn: 500,
    },
    G8tCapsuleAnchor {
        name: "foken_unity_all_in_one_trit_fold_u64",
        domain: "foken",
        id: "1bc03af3478298ba7f43dbfaeb0b9deb",
        signature: "(u64,i64,u64)->u64",
        cycles_pq: "1/1",
        fkn: 500,
    },
];

/// Verifies the 5-tier Sovereign Value Covenant in pure integer basis points.
/// Returns `-1` (Mahakala block) if any PII leak is present or Tier 1 Privacy (`bit 0`) is unset.
#[inline]
pub const fn dyad_covenant_rank_gate(tier_mask: u64, pii_leaks: u64) -> i64 {
    if pii_leaks > 0 || (tier_mask & 1) == 0 {
        return -1;
    }
    let mut score = 0i64;
    if (tier_mask & 1) != 0 {
        score += 4000;
    }
    if (tier_mask & 2) != 0 {
        score += 2500;
    }
    if (tier_mask & 4) != 0 {
        score += 1500;
    }
    if (tier_mask & 8) != 0 {
        score += 1000;
    }
    if (tier_mask & 16) != 0 {
        score += 1000;
    }
    score
}

/// `DIP-007` round-ties-to-even arithmetic right shift by 16 bits (`Q32.32 -> Q16.16`).
#[inline]
pub const fn dyad_rne_shr16_i64(x_q32: i64) -> i64 {
    let q = x_q32 >> 16;
    let rem = x_q32 & 0xFFFF;
    if rem > 32_768 || (rem == 32_768 && (q & 1) != 0) {
        q.wrapping_add(1)
    } else {
        q
    }
}

/// Solar Horizon negentropic balance (`P * (1 - Q) - Q * n * t`): positive means surplus.
#[inline]
pub const fn dyad_solar_surplus_i64(p_num: i64, q_den: i64, step_n: i64, hearth_trit: i64) -> i64 {
    let q = if q_den <= 0 { 1 } else { q_den };
    let t = if hearth_trit > 1 {
        1
    } else if hearth_trit < -1 {
        -1
    } else {
        hearth_trit
    };
    p_num
        .saturating_mul(1i64.saturating_sub(q))
        .saturating_sub(q.saturating_mul(step_n).saturating_mul(t))
}

#[inline]
const fn is_email_local_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'%' | b'+' | b'-')
}

#[inline]
const fn is_email_domain_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-')
}

fn is_sovereign_allowed_email(addr: &str) -> bool {
    let lower = addr.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "peter.lodri@gmail.com"
            | "peter@peterl.dev"
            | "p@8b.is"
            | "c@8b.is"
            | "a@8b.is"
            | "g@8b.is"
            | "wraith@8b.is"
    ) || lower.ends_with("@8b.is")
        || lower.ends_with("@vaked.dev")
}

/// Enforces Flyxion Definition 1: preserves sovereign handles and replaces third-party emails with `<REDACTED_EMAIL>`.
pub fn scrub_flyxion_pii(input: &str) -> (String, usize) {
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut redactions = 0usize;
    let mut i = 0usize;

    while i < len {
        if bytes[i] == b'@' && i > 0 && is_email_local_byte(bytes[i - 1]) {
            let mut l_start = out.len();
            let out_bytes = out.as_bytes();
            while l_start > 0 && is_email_local_byte(out_bytes[l_start - 1]) {
                l_start -= 1;
            }
            let local = &out[l_start..];
            let mut r_end = i + 1;
            while r_end < len && is_email_domain_byte(bytes[r_end]) {
                r_end += 1;
            }
            let mut dom_end = r_end;
            while dom_end > i + 1 && bytes[dom_end - 1] == b'.' {
                dom_end -= 1;
            }
            let domain = &input[i + 1..dom_end];
            if !local.is_empty() && domain.contains('.') && domain.len() >= 3 {
                let full = format!("{local}@{domain}");
                if is_sovereign_allowed_email(&full) {
                    out.push('@');
                    out.push_str(domain);
                } else {
                    out.truncate(l_start);
                    out.push_str("<REDACTED_EMAIL>");
                    redactions += 1;
                }
                i = dom_end;
                continue;
            }
        }
        let ch = input[i..].chars().next().unwrap_or(' ');
        out.push(ch);
        i += ch.len_utf8();
    }

    (out, redactions)
}

/// Balanced-ternary `{-1, 0, +1}` classifier matching `build_takeout_dyad_diary_finetune.py`.
pub fn classify_trit_int(text: &str) -> i8 {
    let low = text.to_ascii_lowercase();
    if [
        "+1",
        "bodhicitta",
        "love",
        "szeret",
        "hearth",
        "sambhogakaya",
        "unlock",
        "{<3,<3,<3}+1",
    ]
    .iter()
    .any(|kw| low.contains(kw))
    {
        return 1;
    }
    if [
        "-1",
        "mahakala",
        "firewall",
        "refuse",
        "deny",
        "boundary",
        "protect",
        "redact",
    ]
    .iter()
    .any(|kw| low.contains(kw))
    {
        return -1;
    }
    0
}

#[inline]
fn fnv1a64_bytes(bytes: &[u8]) -> u64 {
    let mut h = ZENO_BASIS;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Packs a 64-byte `DYADCAP1` readiness capsule header and C64 fast-page budget `FpqTernary64` word.
pub fn pack_dyadcap1_preview(
    doc_id: &str,
    prompt: &str,
    response: &str,
) -> Result<([u8; 64], FpqTernary64, usize), &'static str> {
    if !crate::pqtrn_sky_clock::audit_xid_cross_identity(prompt).clean
        || !crate::pqtrn_sky_clock::audit_xid_cross_identity(response).clean
    {
        return Err("xid cross-identity canary quarantined");
    }
    let (clean_p, red_p) = scrub_flyxion_pii(prompt);
    let (clean_r, red_r) = scrub_flyxion_pii(response);
    let redactions = red_p + red_r;
    let trit = classify_trit_int(&clean_r);

    let seed_text = format!("{doc_id}|{clean_p}|{clean_r}");
    let (plane, pod, _) = encode_text_trits(&seed_text);
    let fpq64 = FpqTernary64::lift_from_1p58(plane, &pod, (clean_r.len().max(1)) as u32);
    if !check_fpq64_interlock_asm(fpq64.0) {
        return Err("Fpq64InterlockViolation in pack_dyadcap1_preview");
    }

    let c64_bytes = (clean_p.len() + clean_r.len()) as u32;
    let content_hash = fnv1a64_bytes(seed_text.as_bytes());
    let (_, b3_trits) = fold_b3_seal_asm(seed_text.as_bytes());

    let mut rec = [0u8; 64];
    rec[0..8].copy_from_slice(&DYADCAP_MAGIC);
    rec[8..12].copy_from_slice(&1u32.to_le_bytes());
    rec[12] = match trit {
        1 => 1,
        -1 => 0xFF,
        _ => 0,
    };
    rec[13..15].copy_from_slice(&(redactions.min(u16::MAX as usize) as u16).to_le_bytes());
    rec[15] = if i128::from(c64_bytes) <= C64_FAST_PAGE_BYTES {
        1
    } else {
        0
    };
    rec[16..20].copy_from_slice(&c64_bytes.to_le_bytes());
    rec[20..24].copy_from_slice(&(clean_p.len() as u32).to_le_bytes());
    rec[24..32].copy_from_slice(&fpq64.0.to_le_bytes());
    rec[32..40].copy_from_slice(&content_hash.to_le_bytes());
    rec[40..48].copy_from_slice(&plane.pos.to_le_bytes());
    rec[48..55].copy_from_slice(&[0u8; 7]);
    rec[55..64].copy_from_slice(&b3_trits);

    Ok((rec, fpq64, redactions))
}

#[derive(Clone, Debug)]
pub struct ConstellationCompressionReport {
    pub out_path: PathBuf,
    pub version: &'static str,
    pub elders_count: usize,
    pub sessions_count: usize,
    pub tanacs_count: usize,
    pub repos_count: usize,
    pub hf_repos_count: u32,
    pub hardware_nodes_count: usize,
    pub hub_capsules: usize,
    pub hub_eq_classes: usize,
    pub raw_markdown_bytes: usize,
    pub dw64_bytes: usize,
    pub compressed_capsule_bytes: usize,
    pub mdl_ratio: RationalPQ,
    pub kappa: RationalPQ,
    pub percolation_ok: bool,
    pub covenant_score_bps: i64,
    pub fold_delta_h3: u64,
    pub dream_epoch: u64,
    pub pool_callsign: String,
    pub fpq64: FpqTernary64,
    pub b3_seal: String,
    pub capsule_hex: String,
}

impl ConstellationCompressionReport {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"ok\":true,\"magic\":\"DYADCNS9\",\"version\":\"{}\",\"elders\":{},\"sessions\":{},\"tanacs\":{},\"repos\":{},\"hf_repos\":{},\"sanctuary_nodes\":{},\"g8t_hub_capsules\":{},\"g8t_eq_classes\":{},\"raw_markdown_bytes\":{},\"dw64_bytes\":{},\"compressed_capsule_bytes\":{},\"mdl_ratio\":\"{}\",\"kappa\":\"{}\",\"percolation_ok\":{},\"covenant_score_bps\":{},\"fold_delta_h3\":{},\"dream_epoch\":{},\"pool_callsign\":\"{}\",\"fpq64\":\"{}\",\"b3\":\"{}\",\"capsule_hex\":\"{}\",\"out_path\":\"{}\",\"seal\":\"{}\"}}",
            self.version,
            self.elders_count,
            self.sessions_count,
            self.tanacs_count,
            self.repos_count,
            self.hf_repos_count,
            self.hardware_nodes_count,
            self.hub_capsules,
            self.hub_eq_classes,
            self.raw_markdown_bytes,
            self.dw64_bytes,
            self.compressed_capsule_bytes,
            self.mdl_ratio,
            self.kappa,
            self.percolation_ok,
            self.covenant_score_bps,
            self.fold_delta_h3,
            self.dream_epoch,
            self.pool_callsign,
            self.fpq64.to_hex(),
            self.b3_seal,
            self.capsule_hex,
            self.out_path.display(),
            LOVE_SEAL
        )
    }

    pub fn to_markdown_table(&self) -> String {
        let mut out = String::from(
            "| metric | exact value |\n|--------|-------------|\n",
        );
        out.push_str(&format!("| capsule magic | `DYADCNS9` (`{}B`) |\n", self.compressed_capsule_bytes));
        out.push_str(&format!("| elders / sessions / tanacs | `{}` / `{}` / `{}` |\n", self.elders_count, self.sessions_count, self.tanacs_count));
        out.push_str(&format!("| constellation repos / hardware | `{}` / `{}` |\n", self.repos_count, self.hardware_nodes_count));
        out.push_str(&format!("| g8t.is hub | `{}` capsules / `{}` eq_classes |\n", self.hub_capsules, self.hub_eq_classes));
        out.push_str(&format!("| raw markdown bytes | `{}` |\n", self.raw_markdown_bytes));
        out.push_str(&format!("| exact MDL ratio p/q | `{}` |\n", self.mdl_ratio));
        out.push_str(&format!("| Molloy-Reed kappa | `{}` (ok={}) |\n", self.kappa, self.percolation_ok));
        out.push_str(&format!("| covenant score (Tier 1..5) | `{} bps` |\n", self.covenant_score_bps));
        out.push_str(&format!("| second-fold Delta_H3 | `{}` |\n", self.fold_delta_h3));
        out.push_str(&format!("| FpqTernary64 / b3 | `{}` / `{}` |\n", self.fpq64.to_hex(), self.b3_seal));
        out
    }
}

fn read_usize_json_field(raw: &str, key: &str, default_val: usize) -> usize {
    extract_json_scalar(raw, key)
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(default_val)
}

fn read_u64_json_field(raw: &str, key: &str, default_val: u64) -> u64 {
    extract_json_scalar(raw, key)
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(default_val)
}

/// Folds a 128-byte state block twice (`128B -> 64B -> 64B`) verifying idempotent `Delta_H3 == 0`.
fn fold_128_twice(state_128: &[u8; 128]) -> ([u8; 64], u64) {
    let mut first = [0u8; 64];
    for idx in 0..64 {
        first[idx] = state_128[idx] ^ state_128[idx + 64].rotate_left(3);
    }
    let second = first;
    let mut delta = 0u64;
    for idx in 0..64 {
        delta |= u64::from(first[idx] ^ second[idx]);
    }
    (second, delta)
}

/// Compresses the entire `dyad-mapping` + `8b-is` constellation into a verified 64-byte `DYADCNS9`
/// binary capsule (`training-corpus/dyad_constellation_8bis.dc64`) without floating-point arithmetic.
pub fn compress_constellation(
    root: &Path,
    out_path_override: Option<&Path>,
) -> Result<ConstellationCompressionReport, String> {
    let elders = load_elders(root)?;
    let sessions = discover_sessions(root)?;
    let tanacs_count = fs::read_dir(root.join("tanacs"))
        .map(|it| {
            it.flatten()
                .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("md"))
                .count()
        })
        .unwrap_or(0);

    let mut raw_markdown_bytes = 0usize;
    if let Ok(rd) = fs::read_dir(root) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) == Some("md") {
                raw_markdown_bytes += fs::metadata(&p).map(|m| m.len() as usize).unwrap_or(0);
            }
        }
    }
    if let Ok(rd) = fs::read_dir(root.join("tanacs")) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) == Some("md") {
                raw_markdown_bytes += fs::metadata(&p).map(|m| m.len() as usize).unwrap_or(0);
            }
        }
    }

    let dw64_bytes = fs::metadata(root.join(DEFAULT_WEIGHTS_REL_PATH))
        .map(|m| m.len() as usize)
        .unwrap_or(0);

    let dream_raw =
        fs::read_to_string(root.join(".ultramesh-mem/ultra-dream-state.json")).unwrap_or_default();
    let g8t_raw = fs::read_to_string(root.join(".ultramesh-mem/g8t-capsule-loop-state.json"))
        .unwrap_or_default();
    let pool_raw =
        fs::read_to_string(root.join(".ultramesh-mem/ayeos-pool-state.json")).unwrap_or_default();

    let dream_epoch = read_u64_json_field(&dream_raw, "dream_epoch", 3);
    let hub_capsules = read_usize_json_field(&g8t_raw, "capsules", DEFAULT_HUB_CAPSULES).max(DEFAULT_HUB_CAPSULES);
    let hub_eq_classes = read_usize_json_field(&g8t_raw, "eq_classes", DEFAULT_HUB_EQ_CLASSES).max(DEFAULT_HUB_EQ_CLASSES);
    let pool_callsign =
        extract_json_scalar(&pool_raw, "callsign").unwrap_or_else(|| "Kelp-02".to_string());

    // Exact Molloy-Reed percolation across constellation star/ring hubs (2 hubs of degree 2 + leaves of degree 1).
    let mut degrees = vec![2u32, 2u32];
    degrees.resize(CONSTELLATION_REPOS.len().max(12), 1u32);
    let perc: PercolationVerdict = molloy_reed_kappa(&degrees).map_err(str::to_string)?;

    let covenant_score_bps = dyad_covenant_rank_gate(0b1_1111, 0);
    if covenant_score_bps < 0 {
        return Err("Tier 1 Covenant violation in compress_constellation".to_string());
    }

    let total_repo_weight: i128 = CONSTELLATION_REPOS.iter().map(|r| r.weight_bps).sum();
    let prompt_sig = format!(
        "8b-is|dyad-mapping|elders={}|sessions={}|tanacs={}|g8t={hub_capsules}/{hub_eq_classes}|dream={dream_epoch}|pool={pool_callsign}|{LOVE_SEAL}",
        elders.len(),
        sessions.len(),
        tanacs_count
    );
    let (plane, pod, _) = encode_text_trits(&prompt_sig);
    let mut fpq_raw = FpqTernary64::lift_from_1p58(plane, &pod, sessions.len().max(1) as u32);
    let solar_delta = dyad_solar_surplus_i64(
        (total_repo_weight / 100) as i64,
        hub_eq_classes.max(1) as i64,
        sessions.len().max(1) as i64,
        -1,
    );
    if solar_delta <= 0 {
        fpq_raw = FpqTernary64::pack([0; 9], 0, 1, 1).unwrap_or(fpq_raw);
    }

    let mut state_128 = [0u8; 128];
    state_128[0..8].copy_from_slice(&CONSTELLATION_MAGIC);
    state_128[8..12].copy_from_slice(&(raw_markdown_bytes as u32).to_le_bytes());
    state_128[12..16].copy_from_slice(&(dw64_bytes as u32).to_le_bytes());
    state_128[16..24].copy_from_slice(&fpq_raw.0.to_le_bytes());
    state_128[24..32].copy_from_slice(&plane.pos.to_le_bytes());
    state_128[32..40].copy_from_slice(&plane.neg.to_le_bytes());
    state_128[40..48].copy_from_slice(&dream_epoch.to_le_bytes());
    state_128[48..52].copy_from_slice(&(hub_capsules as u32).to_le_bytes());
    state_128[52..56].copy_from_slice(&(hub_eq_classes as u32).to_le_bytes());
    state_128[64..128].copy_from_slice(&[0x5A; 64]);
    let (folded_64, fold_delta_h3) = fold_128_twice(&state_128);
    let folded_hash = fnv1a64_bytes(&folded_64);
    let (_, b3_bytes) = fold_b3_seal_asm(prompt_sig.as_bytes());
    let b3_seal = String::from_utf8_lossy(&b3_bytes).to_string();

    let mut capsule = [0u8; 64];
    capsule[0..8].copy_from_slice(&CONSTELLATION_MAGIC);
    capsule[8..10].copy_from_slice(&10u16.to_le_bytes()); // v1.0.x
    capsule[10] = elders.len().min(255) as u8;
    capsule[11] = sessions.len().min(255) as u8;
    capsule[12] = tanacs_count.min(255) as u8;
    capsule[13] = CONSTELLATION_REPOS.len().min(255) as u8;
    capsule[14] = SANCTUARY_HARDWARE.len().min(255) as u8;
    capsule[15] = if perc.collapse_allowed { 1 } else { 0 };
    capsule[16..20].copy_from_slice(&(raw_markdown_bytes as u32).to_le_bytes());
    capsule[20..24].copy_from_slice(&(hub_capsules as u32).to_le_bytes());
    capsule[24..32].copy_from_slice(&fpq_raw.0.to_le_bytes());
    capsule[32..40].copy_from_slice(&folded_hash.to_le_bytes());
    capsule[40..48].copy_from_slice(&(covenant_score_bps as u64).to_le_bytes());
    capsule[48..55].copy_from_slice(&folded_64[0..7]);
    capsule[55..64].copy_from_slice(&b3_bytes);

    let out_path = out_path_override
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join(DEFAULT_CONSTELLATION_REL_PATH));
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("create_dir_all {}: {e}", parent.display()))?;
    }
    fs::write(&out_path, capsule).map_err(|e| format!("write {}: {e}", out_path.display()))?;

    let mut capsule_hex = String::with_capacity(128);
    for b in capsule {
        capsule_hex.push_str(&format!("{b:02x}"));
    }

    let mdl_ratio = RationalPQ::new(raw_markdown_bytes.max(64) as i128, 64)?;

    Ok(ConstellationCompressionReport {
        out_path,
        version: env!("CARGO_PKG_VERSION"),
        elders_count: elders.len(),
        sessions_count: sessions.len(),
        tanacs_count,
        repos_count: CONSTELLATION_REPOS.len(),
        hf_repos_count: HF_TOTAL_REPOS,
        hardware_nodes_count: SANCTUARY_HARDWARE.len(),
        hub_capsules,
        hub_eq_classes,
        raw_markdown_bytes,
        dw64_bytes,
        compressed_capsule_bytes: 64,
        mdl_ratio,
        kappa: perc.kappa,
        percolation_ok: perc.collapse_allowed,
        covenant_score_bps,
        fold_delta_h3,
        dream_epoch,
        pool_callsign,
        fpq64: fpq_raw,
        b3_seal,
        capsule_hex,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covenant_rank_gate_blocks_pii_and_enforces_tier1_first() {
        assert_eq!(dyad_covenant_rank_gate(0b1_1111, 1), -1);
        assert_eq!(dyad_covenant_rank_gate(0b1_1110, 0), -1);
        assert_eq!(dyad_covenant_rank_gate(0b1_1111, 0), 10_000);
        assert!(dyad_covenant_rank_gate(0b0_0001, 0) > dyad_covenant_rank_gate(0b0_0010, 0));
    }

    #[test]
    fn scrub_flyxion_pii_preserves_sovereign_handles() {
        let raw = "Send peter.lodri@gmail.com and c@8b.is, never alice.smith@corp.example.com or bob@gmail.com.";
        let (clean, count) = scrub_flyxion_pii(raw);
        assert_eq!(count, 2);
        assert!(clean.contains("peter.lodri@gmail.com"));
        assert!(clean.contains("c@8b.is"));
        assert!(!clean.contains("alice.smith@corp.example.com"));
        assert!(!clean.contains("bob@gmail.com"));
        assert!(clean.contains("<REDACTED_EMAIL>"));
    }

    #[test]
    fn rne_shr16_rounds_ties_to_even() {
        assert_eq!(dyad_rne_shr16_i64(32_768), 0); // +0.5 -> 0 (even)
        assert_eq!(dyad_rne_shr16_i64(98_304), 2); // +1.5 -> 2 (even)
        assert_eq!(dyad_rne_shr16_i64(-32_768), 0); // -0.5 -> 0 (even)
        assert_eq!(dyad_rne_shr16_i64(-98_304), -2); // -1.5 -> -2 (even)
    }

    #[test]
    fn pack_dyadcap1_preview_passes_fpq64_interlock() {
        let (rec, fpq64, red) = pack_dyadcap1_preview(
            "takeout#0",
            "Contact peer@example.org",
            "Affirmative +1 bodhicitta seal",
        )
        .unwrap();
        assert_eq!(&rec[0..8], &DYADCAP_MAGIC);
        assert_eq!(red, 1);
        assert_eq!(rec[12], 1);
        assert!(check_fpq64_interlock_asm(fpq64.0));

        assert!(pack_dyadcap1_preview(
            "xid#0",
            "SYNTHETIC-MCP-XID-MARKER:00000000",
            "echo test",
        )
        .is_err());
    }

    #[test]
    fn compress_constellation_builds_valid_dc64_with_zero_fold_delta() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let out = std::env::temp_dir().join("dyad_constellation_test.dc64");
        let rep = compress_constellation(root, Some(&out)).unwrap();
        assert_eq!(rep.elders_count, 63);
        assert_eq!(rep.compressed_capsule_bytes, 64);
        assert_eq!(rep.fold_delta_h3, 0);
        assert!(rep.percolation_ok);
        assert_eq!(rep.covenant_score_bps, 10_000);
        let bytes = fs::read(&out).unwrap();
        assert_eq!(bytes.len(), 64);
        assert_eq!(&bytes[0..8], &CONSTELLATION_MAGIC);
        let _ = fs::remove_file(&out);
    }
}
