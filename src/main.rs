#![deny(clippy::float_arithmetic)]

//! `dyad` — sovereign zero-float CLI for `dyad-mapping` (Rust + ARM64 ASM + built-in 1.58-bit ternary models).

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use dyad_mapping::acausal::simulate_brake_cycle;
use dyad_mapping::android_agy::{
    AgySwarmGraph, DogfoodTelemetrySample, MaleVoicePreset, ANDROID_TARGET_ABI,
};
use dyad_mapping::asm_aarch64::{
    check_fpq64_interlock_asm, check_fpq64_interlock_scalar, complex_trit_dot64_asm,
    complex_trit_dot64_scalar, contract64_trit_i16_neon, contract64_trit_i16_scalar,
    dyadic_bitshift_asm, fold_b3_seal_asm, fold_b3_seal_scalar, read_cntvct, trit_dot64_asm,
    trit_dot64_scalar,
};
use dyad_mapping::beehive_router::{
    BeehiveDyadRouter, DEFAULT_WEIGHTS_REL_PATH, GAIA_MODE_FULL, GAIA_MODE_NAME,
};
use dyad_mapping::book::build_or_check;
use dyad_mapping::cheet_bridge::{
    cheet_chat_turn, cheet_mem8_recall, cheet_mem8_remember, probe_cheet_and_ollama,
    DEFAULT_CHEET_API_URL, DEFAULT_CHEET_MODEL, DEFAULT_OLLAMA_URL,
};
use dyad_mapping::constellation_compress::compress_constellation;
use dyad_mapping::council::{load_elders, render_session, write_session};
use dyad_mapping::dyadic::{
    analyze_orbit, ising_rg_step, parse_rational, takagi_partial,
    verify_frobenius_perron_bernoulli, RationalPQ,
};
use dyad_mapping::foken_smol_unifier::{
    render_sovereign_agents_md, run_foken_unity_suite, run_smol_playbook_suite,
};
use dyad_mapping::osc9000_simd_css::{
    audit_wasm_zero_float_opcodes, osc9000_step_exact, render_css_custom_properties,
    OSC9000_FASM_WASM,
};
use dyad_mapping::ospop_hf_ayeos::{
    ayeos_ayem158_branchless_dot16, ayeos_q4_g64_unpack_block, eightb_seal_litany_64b,
    ingest_takeout_split_sanctuary, mlxquant_tqir_base243_dot5_i64, ospop_anyrate2_dot_q16,
    ospop_dwm_split_band_q15, ospop_fwht8_inplace_i64, ospop_loopkit_step, ospop_pack5_trits,
    ospop_pqm_scale_rne_i64, LoopKitVerdict, HF_EIGHTB_DATASETS, HF_EIGHTB_MODELS,
    HF_PEETPEDRO_DATASETS, HF_PEETPEDRO_MODELS, HF_PEETPEDRO_SPACES, HF_SOVEREIGN_ARTIFACTS,
    HF_TOTAL_DOWNLOADS, HF_TOTAL_REPOS,
};
use dyad_mapping::phx_bridge::{run_phx_suite, HumanLens as PhxHumanLens};
use dyad_mapping::pqtrn_sky_clock::{
    run_pqtrn_suite, run_triad_sky_clock, TriadClockConfig,
};
use dyad_mapping::smart_glass::run_smart_glass_suite;
use dyad_mapping::tokenlab_bridge::{
    call_tokenlab_curl, project_systemone_response_zero_float, resolve_tokenlab_api_key,
    TOKENLAB_MODELS,
};
use dyad_mapping::research_unifier::{
    agy_connected_hub_adjacency, agy_star_ring_degrees, bipartite_edge_density, encode_hex,
    erdos_steiner_center, molloy_reed_kappa, pack_research_synthesis_envelope,
    simulate_ultra_humus_cycle, ComplexTritPlane64, M8AFrame, Mem8WaveMandala, Q16_ONE,
};
use dyad_mapping::ternary_model::{
    breath_cycle, encode_text_trits, TernaryBitNet64, TritPlane64,
};
use dyad_mapping::training_corpus::build_training_corpus;
use dyad_mapping::ultra_dream::{
    run_ultra_dream_consolidation, DEFAULT_DREAM_CYCLES, DEFAULT_DREAM_STATE_REL_PATH,
    ONTOLOGICAL_BOUNDARY,
};
use dyad_mapping::ultra_wire::{
    format_aaak_wire_frame, pack_beehive_envelope, probe_hermes, probe_mempalace, LOVE_SEAL,
};
use dyad_mapping::ultrawire_hub::{RunningServer, UltrawireConfig, UltrawireHub};

const TODAY: &str = "2026-11-28";

fn repo_root() -> PathBuf {
    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if cwd.join("essences.md").exists() {
        cwd
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }
}

fn print_help() {
    println!(
        "dyad {} — sovereign Rust + ARM64 ASM + built-in ternary engine\n\
         \n\
         USAGE:\n\
           dyad council --list\n\
           dyad council [--stdout] [--ternary] \"<question>\"\n\
           dyad book [--check]\n\
           dyad shift [p/q] [--base 2|3] [--steps N]\n\
           dyad model [\"<prompt>\"]\n\
           dyad plant [--steps N]\n\
           dyad wire [--aaak \"<note>\"]\n\
           dyad agy [--voice am_michael|am_adam|bm_george|bm_lewis] [--steps N] [--utterance \"<text>\"] [--correct \"<text>\"]\n\
           dyad gaia [\"<prompt>\"] [--json]\n\
           dyad weights [--status] [--init] [--consolidate] [--program <target> <stimulus> [--polarity +1|-1|0]] [--json]\n\
           dyad dream [--cycles N] [--idle-secs S] [--status] [--json]\n\
           dyad corpus [--out-dir <dir>] [--telemetry <jsonl> | --no-telemetry]\n\
           dyad compress [--out <path>] [--json]\n\
           dyad ospop [--json]\n\
           dyad hf [--json]\n\
           dyad ayeos [--json]\n\
           dyad takeout --input <dir> [--private-out <dir>] [--public-out <dir>] [--quarantine <csv>] [--json]\n\
           dyad glass [--epochs N] [--azimuth DEG] [--strides N] [--program <target> --amber N --blue N --uv N] [--json]\n\
           dyad phx [--tummo 0..15] [--water 0..15] [--mala 0..107] [--mandala-page 0..3] [--lens ALL|EN|FI|LA|HU|SA|MYA|JA] [--write] [--json]\n\
           dyad tokenlab [--models] [--decide \"<situation>\" [--model d3-flash|d3|Clef]] [--chat \"<prompt>\" [--model Qwen3.8-27B]] [--json]\n\
           dyad cheet [--status] [--ask \"<message>\"] [--remember \"<note>\"] [--recall \"<query>\"] [--url http://127.0.0.1:8888] [--ollama http://127.0.0.1:11434] [--model qwen3.6:latest] [--json]\n\
           dyad pqtrn [--preset hue|peter|bob|warm_comfort] [--audit-capsules] [--check-xid \"<text>\"] [--json]\n\
           dyad clock [--lat <mdeg>] [--lon <mdeg>] [--human-ms <ms>] [--mala 0..107] [--preset hue|peter|bob|warm_comfort] [--live-sky] [--json]\n\
           dyad smol [--json]\n\
           dyad foken [--agents-md] [--json]\n\
           dyad osc [--mala 0..107] [--gain N] [--trig N] [--live-sky] [--css] [--json]\n\
           dyad serve [--listen 0.0.0.0:9120]\n\
           dyad sleep [--cycles 108] [--live-sky] [--json]\n\\
           dyad m8a [--epoch N] [--out <path>]\n\
           dyad research [--days N]\n\
           dyad bench",
        env!("CARGO_PKG_VERSION")
    );
}

fn run_council(args: &[String]) -> Result<(), String> {
    let root = repo_root();
    let elders = load_elders(&root)?;
    let list = args.iter().any(|a| a == "--list");
    if list {
        for e in &elders {
            let preview: String = e.key.chars().take(70).collect();
            println!("  {:<6} {}  —  {}", e.tag(), e.name, preview);
        }
        println!("\n  {} voices seated · no center", elders.len());
        return Ok(());
    }

    let stdout = args.iter().any(|a| a == "--stdout");
    let ternary = args.iter().any(|a| a == "--ternary" || a == "--ask");
    let question = args
        .iter()
        .find(|a| !a.starts_with('-'))
        .ok_or_else(|| "council requires a question or --list".to_string())?;

    if stdout {
        println!("{}", render_session(question, &elders, ternary, TODAY));
    } else {
        let out = write_session(&root, question, &elders, ternary, TODAY)?;
        let rel = out.strip_prefix(&root).unwrap_or(&out);
        println!(
            "council convened → {}  ({} voices)  [{}]",
            rel.display(),
            elders.len(),
            if ternary {
                "ternary resonance"
            } else {
                "seats held for the pen"
            }
        );
    }
    Ok(())
}

fn run_book(args: &[String]) -> Result<(), String> {
    let root = repo_root();
    let check_only = args.iter().any(|a| a == "--check");
    let (bytes, sessions) = build_or_check(&root, check_only)?;
    if check_only {
        println!("dyad-diary book [check]: {bytes} bytes, {sessions} sessions assembled cleanly");
    } else {
        println!("dyad-diary book: {bytes} bytes, {sessions} sessions written");
    }
    Ok(())
}

fn run_shift(args: &[String]) -> Result<(), String> {
    let mut base = 2u32;
    let mut steps = 8usize;
    let mut spec = "11/24".to_string();

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--base" if i + 1 < args.len() => {
                base = args[i + 1]
                    .parse()
                    .map_err(|e| format!("bad --base: {e}"))?;
                i += 2;
            }
            "--steps" if i + 1 < args.len() => {
                steps = args[i + 1]
                    .parse()
                    .map_err(|e| format!("bad --steps: {e}"))?;
                i += 2;
            }
            s if !s.starts_with('-') => {
                spec = s.to_string();
                i += 1;
            }
            other => return Err(format!("unknown shift flag: {other}")),
        }
    }

    let x0 = parse_rational(&spec)?;
    let rep = analyze_orbit(x0, base, steps).map_err(str::to_string)?;
    let orbit_str: Vec<String> = rep.orbit.iter().map(|r| r.to_string()).collect();
    println!("shift T_{base}(x) = {base}x mod 1 from {}", rep.x0);
    println!("  orbit         : {}", orbit_str.join(" -> "));
    println!(
        "  digits        : {:?}",
        rep.digits
    );
    println!(
        "  cycle         : transient_k={:?} period_q={:?}",
        rep.transient_k, rep.period_q
    );
    println!(
        "  53-bit trunc  : start={} -> step_{}={}",
        rep.truncated_53[0],
        steps,
        rep.truncated_53[steps]
    );
    for deg in 0..=3 {
        let (lhs, rhs, res) =
            verify_frobenius_perron_bernoulli(base, deg, rep.x0).map_err(str::to_string)?;
        println!("  L_{base}(B_{deg})     : lhs={lhs} rhs={rhs} residual={res}");
    }
    let takagi = takagi_partial(rep.x0, RationalPQ::new(1, 2).unwrap(), 4).map_err(str::to_string)?;
    let rg = ising_rg_step(rep.x0).map_err(str::to_string)?;
    println!("  takagi(w=1/2) : {takagi}");
    println!("  ising_rg_step : {} -> {rg}", rep.x0);
    Ok(())
}

fn run_model(args: &[String]) -> Result<(), String> {
    let prompt = args
        .iter()
        .find(|a| !a.starts_with('-'))
        .map(String::as_str)
        .unwrap_or("entropy is the source. surfaces touch at the correct angle.");
    let (plane, pod, anchors) = encode_text_trits(prompt);
    let unit_a = TernaryBitNet64::from_seed(0x5F74_5302_BDDB_B7DE);
    let (_, a_out) = unit_a.infer(&pod, RationalPQ::new(3, 4).unwrap());
    let rep = breath_cycle(
        &[
            prompt,
            "11/24 -> 2/3 <-> 1/3 · p/q exact rationals · 0x5F745302BDDBB7DE",
        ],
        6,
    );
    println!("ternary 1.58b model (Unit A 3/4 ↔ Unit B 1/4 + Hebbian)");
    println!("  input pTrn    : {}", plane.format_trits(32));
    println!("  unit_a qTrn   : {}", a_out.format_trits(32));
    println!("  unit_a_cycle  : {}", rep.unit_a_plane.format_trits(32));
    println!("  unit_b_cycle  : {}", rep.unit_b_plane.format_trits(32));
    println!(
        "  bridge        : dot={:+} hebbian_l1={} anchor_lanes={} (input_anchors={}) ticks={}",
        rep.bridge_resonance,
        rep.hebbian_l1,
        rep.anchor_bits,
        anchors.count_ones(),
        rep.ticks
    );
    Ok(())
}

fn run_plant(args: &[String]) -> Result<(), String> {
    let mut steps = 2000usize;
    let mut i = 0usize;
    while i < args.len() {
        if args[i] == "--steps" && i + 1 < args.len() {
            steps = args[i + 1]
                .parse()
                .map_err(|e| format!("bad --steps: {e}"))?;
            i += 2;
        } else {
            return Err(format!("unknown plant flag: {}", args[i]));
        }
    }
    let sum = simulate_brake_cycle(steps, 200);
    println!("acausal FrictionBrakeCycleTwin ({steps} steps @ dt={}ms)", sum.dt_ms);
    println!("  final_speed   : {} mm/s", sum.final_speed_mm_s);
    println!("  peak_disk_temp: {} mK", sum.peak_disk_mk);
    println!("  peak_pad_temp : {} mK", sum.peak_pad_mk);
    println!("  min_mu_milli  : {} (fade from 400)", sum.min_mu_milli);
    println!(
        "  conservation  : max_torque_residual={} mN*m, max_heat_residual={} mW",
        sum.max_torque_residual_mnm, sum.max_heat_residual_mw
    );
    Ok(())
}

fn run_bench() {
    let t0 = read_cntvct();
    let mut acc = 0i64;
    let pod = [123i16; 64];
    let seal_probe = b"ANDROID_AGY:{<3,<3,<3}+1|am_michael|mempalace=56708|hermes=9119";
    for step in 0u64..1000 {
        let ap = 0x5555_5555_5555_5555u64 ^ step;
        let an = 0x2222_2222_2222_2222u64 & !ap;
        let bp = 0x1111_1111_1111_1111u64;
        let bn = 0x4444_4444_4444_4444u64;
        let d_asm = trit_dot64_asm(ap, an, bp, bn);
        let d_sca = trit_dot64_scalar(ap, an, bp, bn);
        assert_eq!(d_asm, d_sca);
        let c_neon = contract64_trit_i16_neon(ap, an, &pod);
        let c_sca = contract64_trit_i16_scalar(ap, an, &pod);
        assert_eq!(c_neon, c_sca);
        let cx_asm = complex_trit_dot64_asm(ap, an, bp, bn, bp, bn, ap, an).unwrap();
        let cx_sca = complex_trit_dot64_scalar(ap, an, bp, bn, bp, bn, ap, an).unwrap();
        assert_eq!(cx_asm, cx_sca);
        let seal_a = fold_b3_seal_asm(seal_probe);
        let seal_s = fold_b3_seal_scalar(seal_probe);
        assert_eq!(seal_a, seal_s);
        let fpq_probe = (0b01_00_10_01u64 << 44) | ((step + 1) << 20) | ((step % 17) + 1);
        assert_eq!(
            check_fpq64_interlock_asm(fpq_probe),
            check_fpq64_interlock_scalar(fpq_probe)
        );
        let shifted = dyadic_bitshift_asm(0xB504_F333_F9DE_6484u64, (step % 64) as u32);
        acc = acc.wrapping_add(
            i64::from(d_asm)
                + i64::from(c_neon)
                + i64::from(cx_asm.0)
                + (seal_a.0 & 1) as i64
                + (shifted & 1) as i64,
        );
    }
    let t1 = read_cntvct();

    let tg0 = read_cntvct();
    let mut graph = AgySwarmGraph::new(MaleVoicePreset::AmMichael);
    for s in 0..1000u32 {
        let _ = graph.step(if s % 2 == 0 {
            "hermes mempalace 8b-agy"
        } else {
            "tavesz bachtalo agy"
        });
    }
    let tg1 = read_cntvct();

    let tm0 = read_cntvct();
    let mut mandala = Mem8WaveMandala::default();
    mandala.inject_impulse(32, 32, Q16_ONE * 8);
    let _ = mandala.toss_crystal_settle();
    let tm1 = read_cntvct();

    println!(
        "aarch64 asm/neon parity: 1000/1000 vectors, 0 mismatches, simd_ticks={}, agy1000_ticks={}, mem8_toss_ticks={}, acc={acc}",
        t1.saturating_sub(t0),
        tg1.saturating_sub(tg0),
        tm1.saturating_sub(tm0)
    );
}

fn run_research(args: &[String]) -> Result<(), String> {
    let mut days = 365u32;
    let mut i = 0usize;
    while i < args.len() {
        if args[i] == "--days" && i + 1 < args.len() {
            days = args[i + 1]
                .parse()
                .map_err(|e| format!("bad --days: {e}"))?;
            i += 2;
        } else {
            return Err(format!("unknown research flag: {}", args[i]));
        }
    }

    let perc = molloy_reed_kappa(&agy_star_ring_degrees()).map_err(str::to_string)?;
    let supercrit = molloy_reed_kappa(&[4, 4, 2]).map_err(str::to_string)?;

    let mut mandala = Mem8WaveMandala::default();
    mandala.inject_impulse(32, 32, Q16_ONE * 8);
    let toss = mandala.toss_crystal_settle();

    let cx_a = ComplexTritPlane64::new(
        TritPlane64::new(0x55, 0x0A).unwrap(),
        TritPlane64::new(0x01, 0x00).unwrap(),
    )
    .map_err(str::to_string)?;
    let cx_dot = cx_a.dot(cx_a).map_err(str::to_string)?;

    let humus = simulate_ultra_humus_cycle(days).map_err(str::to_string)?;
    let env = pack_research_synthesis_envelope(&perc, &toss, &humus);

    println!("DYAD × ULTRA UNIFIED RESEARCH SYNTHESIS ({LOVE_SEAL})");
    println!(
        "  molloy-reed   : AGY kappa={} ({:?}, bonobo_exact={}, trit={:+}) | supercrit collapse_allowed={}",
        perc.kappa, perc.regime, perc.bonobo_exact, perc.resonance_trit, supercrit.collapse_allowed
    );
    println!(
        "  mem8+TOSS     : 64x64 Q16.16 E0={} -> Ef={} ({} stages, ticks={})",
        toss.initial_energy_q16, toss.final_energy_q16, toss.stages, toss.ticks
    );
    println!(
        "  spherepopfold : complex T_C dot={:?} (parity interlock verified)",
        cx_dot
    );
    println!(
        "  project-ultra : {days}d H_maom={}mg C_char={}mg R_t={} (recal_trance={}) omega={}milli",
        humus.h_maom_mg,
        humus.c_char_mg,
        humus.recalcitrance,
        humus.recal_trance_locked,
        humus.omega_crumb_milli
    );
    println!("  synth_seal    : {env}");
    Ok(())
}

fn run_m8a(args: &[String]) -> Result<(), String> {
    let mut epoch = 1u64;
    let mut out_path: Option<PathBuf> = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--epoch" if i + 1 < args.len() => {
                epoch = args[i + 1]
                    .parse()
                    .map_err(|e| format!("bad --epoch: {e}"))?;
                i += 2;
            }
            "--out" if i + 1 < args.len() => {
                out_path = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            other => return Err(format!("unknown m8a flag: {other}")),
        }
    }

    let perc = molloy_reed_kappa(&agy_star_ring_degrees()).map_err(str::to_string)?;
    let adj = agy_connected_hub_adjacency();
    let (hub, dist_sum) = erdos_steiner_center(&adj).ok_or("disconnected hub graph")?;
    let density =
        bipartite_edge_density(&adj, &[0, 1, 2, 3], &[4, 5, 6, 7, 8, 9, 10, 11]).map_err(str::to_string)?;

    let mut mandala = Mem8WaveMandala::default();
    mandala.inject_impulse(32, 32, Q16_ONE * 8);
    let _ = mandala.toss_crystal_settle();
    let humus = simulate_ultra_humus_cycle(365).map_err(str::to_string)?;
    let frame = M8AFrame::from_synthesis(epoch, &perc, &mandala, &humus);
    let raw = frame.encode();

    if let Some(p) = &out_path {
        std::fs::write(p, raw).map_err(|e| format!("write {}: {e}", p.display()))?;
    }

    println!("MEMNET .m8a 64-byte binary capsule ({LOVE_SEAL})");
    println!("  epoch         : {}", frame.epoch);
    println!(
        "  kappa         : {}/{} (collapse_allowed={} steiner_hub=node_{hub} dist={dist_sum} density={density})",
        frame.kappa_num,
        frame.kappa_den,
        frame.collapse_allowed()
    );
    println!("  wave_root_u64 : 0x{:016x}", frame.wave_root_hash);
    println!("  seal_hash_u64 : 0x{:016x}", frame.seal_hash);
    println!("  m8a_hex_64b   : {}", encode_hex(&raw));
    if let Some(p) = &out_path {
        println!("  written       : {}", p.display());
    }
    Ok(())
}

fn run_wire(args: &[String]) {
    let hermes = probe_hermes();
    let mp = probe_mempalace();
    let mut note = "MemPalace+Hermes+ultrawire.rs+ANDROID_AGY:{<3,<3,<3}+1";
    let mut i = 0usize;
    while i < args.len() {
        if args[i] == "--aaak" && i + 1 < args.len() {
            note = args[i + 1].as_str();
            i += 2;
        } else if !args[i].starts_with('-') {
            note = args[i].as_str();
            i += 1;
        } else {
            i += 1;
        }
    }
    let frame = format_aaak_wire_frame("ALB", "ultra-wire", note, 5);
    let seal = pack_beehive_envelope(
        "wire",
        &format!(
            "target={ANDROID_TARGET_ABI}|mp_port={}|hermes_port={}|hermes_pid={}|seal={LOVE_SEAL}",
            mp.port_56708_open, hermes.port_9119_open, hermes.pid
        ),
    );
    println!("ULTRA-WIRE topology (MacBook.local -> Android {ANDROID_TARGET_ABI} · Rust + ARM64 ASM + Go)");
    println!(
        "  mempalace     : home={} port_56708={} sqlite_mib={} id=\"{}\"",
        mp.home_exists, mp.port_56708_open, mp.sqlite_mib, mp.identity
    );
    println!(
        "  hermes-agent  : home={} version={} state={} pid={} sock={} state_db={} port_9119={}",
        hermes.home_exists,
        hermes.code_version,
        hermes.gateway_state,
        hermes.pid,
        hermes.socket_exists,
        hermes.state_db_exists,
        hermes.port_9119_open
    );
    println!("  aaak_frame    : {frame}");
    println!("  beehive_seal  : {seal}");
}

fn run_agy(args: &[String]) -> Result<(), String> {
    let mut voice = MaleVoicePreset::AmMichael;
    let mut steps = 3usize;
    let mut utterance = "tavesz bachtalo agy".to_string();
    let mut corrected: Option<String> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--voice" if i + 1 < args.len() => {
                voice = MaleVoicePreset::from_id(&args[i + 1])
                    .ok_or_else(|| format!("unknown male voice preset: {}", args[i + 1]))?;
                i += 2;
            }
            "--steps" if i + 1 < args.len() => {
                steps = args[i + 1]
                    .parse()
                    .map_err(|e| format!("bad --steps: {e}"))?;
                i += 2;
            }
            "--utterance" if i + 1 < args.len() => {
                utterance = args[i + 1].clone();
                i += 2;
            }
            "--correct" if i + 1 < args.len() => {
                corrected = Some(args[i + 1].clone());
                i += 2;
            }
            other => return Err(format!("unknown agy flag: {other}")),
        }
    }

    let mut graph = AgySwarmGraph::new(voice);
    let mut last_report = None;
    for s in 0..steps.max(1) {
        let stim = format!("{utterance} step={s}");
        last_report = Some(graph.step(&stim));
    }
    let rep = last_report.expect("steps.max(1) guarantees at least one step");
    let dogfood = DogfoodTelemetrySample {
        session_seq: u64::from(rep.mempalace_recalls) + rep.step_count,
        voice,
        opus_frames_20ms: 42,
        asr_raw: utterance,
        asr_corrected: corrected,
        wifakerf_hash: 0x5F74_5302_BDDB_B7DE,
        ambient_db: 38,
        motion_class: "stationary".to_string(),
        battery_permille: 860,
        thermal_mk: 305_150,
        mempalace_recalls: rep.mempalace_recalls,
        outcome_trit: 1,
    };

    println!(
        "ANDROID AGY ({ANDROID_TARGET_ABI} · voice={} · {} nodes · ticks={} · {LOVE_SEAL})",
        voice.as_id(),
        graph.nodes.len(),
        rep.cntvct_ticks
    );
    for node in &graph.nodes {
        println!(
            "  {:<18} ({:?}) pos=({:+4},{:+4}) energy={} trit={:+}",
            node.id, node.ring, node.x_milli, node.y_milli, node.energy_milli, node.trit_state
        );
    }
    println!("  graph_seal    : {}", rep.envelope);
    println!("  dogfood_seal  : {}", dogfood.to_sealed_envelope());
    Ok(())
}

fn escape_json_cli(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn run_gaia(args: &[String]) -> Result<(), String> {
    let json_out = args.iter().any(|a| a == "--json");
    let prompt = args
        .iter()
        .find(|a| !a.starts_with('-'))
        .map(String::as_str)
        .unwrap_or("itt es most ahogy a dolgok vannak three little birds one love");
    let root = repo_root();
    let weights_path = root.join(DEFAULT_WEIGHTS_REL_PATH);
    let mut router = BeehiveDyadRouter::from_root_with_weights(&root)?;
    let rep = router.route(prompt, 3);
    if weights_path.exists() {
        let _ = router.save_weights_dw64(&weights_path);
    }
    let witnesses: Vec<String> = rep.winners.iter().map(|w| w.name.clone()).collect();
    let witness_str = witnesses.join(", ");

    if json_out {
        println!(
            "{{\"mode\":\"{}\",\"step\":{},\"active_cells\":[{},{},{}],\"kappa\":\"{}\",\"fused_fpq64\":\"{}\",\"witnesses\":\"{}\",\"spoken_reply\":\"{}\",\"envelope\":\"{}\",\"seal\":\"{LOVE_SEAL}\"}}",
            rep.mode,
            rep.step,
            rep.active_cells[0],
            rep.active_cells[1],
            rep.active_cells[2],
            rep.percolation.kappa,
            rep.fused_fpq64.to_hex(),
            escape_json_cli(&witness_str),
            escape_json_cli(&rep.spoken_reply),
            escape_json_cli(&rep.envelope),
        );
    } else {
        println!("{GAIA_MODE_FULL} ({LOVE_SEAL})");
        println!(
            "  mode/cells    : {} hex-cells={:?} ({} Essence mini-models)",
            rep.mode,
            rep.active_cells,
            router.models.len()
        );
        println!(
            "  fpqTernary64  : {} (fused p/q={} · κ={} · collapse_allowed={} · {} ticks)",
            rep.fused_fpq64.to_hex(),
            rep.fused_ratio,
            rep.percolation.kappa,
            rep.percolation.collapse_allowed,
            rep.ticks
        );
        for w in &rep.winners {
            println!(
                "  seat #{:<2} c{}    : {} ({}) score={:+} fpq={}",
                w.seat_idx,
                w.cell_id,
                w.name,
                w.tag,
                w.score,
                w.fpq64.to_hex()
            );
        }
        println!("  spoken_reply  : {}", rep.spoken_reply);
        println!("  beehive_seal  : {}", rep.envelope);
    }
    Ok(())
}

fn run_corpus(args: &[String]) -> Result<(), String> {
    let root = repo_root();
    let mut out_dir = root.join("training-corpus");
    let default_tele = root.join(".ultramesh-mem").join("agy-telemetry.jsonl");
    let mut telemetry: Option<PathBuf> = default_tele.exists().then_some(default_tele);

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--out-dir" if i + 1 < args.len() => {
                out_dir = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            "--telemetry" if i + 1 < args.len() => {
                telemetry = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--no-telemetry" => {
                telemetry = None;
                i += 1;
            }
            other => return Err(format!("unknown corpus flag: {other}")),
        }
    }

    let sum = build_training_corpus(&root, &out_dir, telemetry.as_deref())?;
    println!("{GAIA_MODE_NAME} RUST + BARE-METAL ARM64 TRAINING CORPUS ({LOVE_SEAL})");
    println!(
        "  records       : total={} (essences={}, diary+pillars={}, asm+rust={}, telemetry={})",
        sum.total_records,
        sum.essence_records,
        sum.session_records,
        sum.systems_asm_records,
        sum.telemetry_records
    );
    println!(
        "  fpqTernary64  : {} | dot_sum={} | b3={}",
        sum.corpus_fpq64.to_hex(),
        sum.total_dot_sum,
        sum.b3_seal
    );
    println!("  orpo_jsonl    : {}", sum.orpo_jsonl_path.display());
    println!("  baremetal_bin : {}", sum.baremetal_bin_path.display());
    println!("  baremetal_asm : {}", sum.baremetal_asm_path.display());
    Ok(())
}

fn sota_inventory_flags() -> (bool, bool, bool) {
    let qwen_ok = PathBuf::from("/tmp/agy-qwen25/qwen2.5-1.5b-instruct-q4_k_m.gguf").exists();
    let whisper_ok = PathBuf::from("/tmp/agy-whisper-small/model.safetensors").exists();
    let hu_tts_ok =
        PathBuf::from("/tmp/agy-tts/vits-piper-hu_HU-imre-medium/hu_HU-imre-medium.onnx").exists();
    (qwen_ok, whisper_ok, hu_tts_ok)
}

fn run_weights(args: &[String]) -> Result<(), String> {
    let json_out = args.iter().any(|a| a == "--json");
    let init = args.iter().any(|a| a == "--init");
    let consolidate = args.iter().any(|a| a == "--consolidate");

    let mut polarity: i8 = 1;
    let mut program_pair: Option<(String, String)> = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--json" | "--status" | "--init" | "--consolidate" => {
                i += 1;
            }
            "--polarity" if i + 1 < args.len() => {
                let p = args[i + 1]
                    .parse::<i8>()
                    .map_err(|e| format!("bad --polarity: {e}"))?;
                polarity = p.clamp(-1, 1);
                i += 2;
            }
            "--program" if i + 2 < args.len() => {
                program_pair = Some((args[i + 1].clone(), args[i + 2].clone()));
                i += 3;
            }
            "--program" => {
                return Err("--program requires <target> and <stimulus>".to_string());
            }
            other => return Err(format!("unknown weights flag: {other}")),
        }
    }

    let root = repo_root();
    let weights_path = root.join(DEFAULT_WEIGHTS_REL_PATH);
    let mut router = if init || !weights_path.exists() {
        BeehiveDyadRouter::from_root(&root)?
    } else {
        BeehiveDyadRouter::from_root_with_weights(&root)?
    };

    let mut mutated_now = 0u32;
    let mut matched_names: Vec<String> = Vec::new();
    let mut sample_fpq_hex = String::from("0x0000000000000001");
    let mut tele_turns = 0usize;

    if consolidate {
        let tele_path = root.join(".ultramesh-mem").join("agy-telemetry.jsonl");
        let (t, m) = router.consolidate_telemetry_jsonl(&tele_path)?;
        tele_turns = t;
        mutated_now += m;
    }

    if let Some((target, stimulus)) = program_pair {
        let rep = router.program_target(&target, &stimulus, polarity)?;
        mutated_now += rep.mutated_synapses;
        matched_names = rep.matched_names;
        sample_fpq_hex = rep.sample_fpq64.to_hex();
    }

    let need_save = init || !weights_path.exists() || consolidate || !matched_names.is_empty();
    let (bytes_written, b3_trits) = if need_save {
        router.save_weights_dw64(&weights_path)?
    } else {
        let raw_len = std::fs::metadata(&weights_path)
            .map(|m| m.len() as usize)
            .unwrap_or(0);
        let msg = format!(
            "models={}|epochs={}|synapses={}",
            router.models.len(),
            router.total_program_epochs(),
            router.total_active_synapses()
        );
        (raw_len, fold_b3_seal_asm(msg.as_bytes()).1)
    };
    let b3_str = core::str::from_utf8(&b3_trits).unwrap_or("000000000");
    let (qwen_ok, whisper_ok, hu_tts_ok) = sota_inventory_flags();
    let active_synapses = router.total_active_synapses();
    let total_epochs = router.total_program_epochs();
    let model_count = router.models.len();

    if json_out {
        let names_csv = matched_names.join(", ");
        println!(
            "{{\"ok\":true,\"mode\":\"{GAIA_MODE_NAME}\",\"models\":{model_count},\"active_synapses\":{active_synapses},\"total_program_epochs\":{total_epochs},\"mutated_synapses\":{mutated_now},\"consolidated_turns\":{tele_turns},\"matched\":\"{}\",\"sample_fpq64\":\"{}\",\"dw64_bytes\":{bytes_written},\"dw64_path\":\"{}\",\"b3\":\"{b3_str}\",\"sota_local\":{{\"qwen25_gguf\":{qwen_ok},\"whisper_small\":{whisper_ok},\"piper_hu_tts\":{hu_tts_ok}}},\"seal\":\"{LOVE_SEAL}\"}}",
            escape_json_cli(&names_csv),
            escape_json_cli(&sample_fpq_hex),
            escape_json_cli(&weights_path.display().to_string()),
        );
    } else {
        println!("{GAIA_MODE_FULL} LIVE WEIGHT-PROGRAMMING ({LOVE_SEAL})");
        println!(
            "  dw64_capsule  : {} ({bytes_written} bytes, {model_count} Essences, b3={b3_str})",
            weights_path.display()
        );
        println!(
            "  ternary_state : active_synapses={active_synapses} epochs={total_epochs} mutated_now={mutated_now} tele_turns={tele_turns}"
        );
        if !matched_names.is_empty() {
            println!(
                "  programmed    : [{}] sample_fpq64={}",
                matched_names.join(", "),
                sample_fpq_hex
            );
        }
        println!(
            "  local_sota    : qwen2.5-1.5b-q4={qwen_ok} whisper-small={whisper_ok} piper-hu={hu_tts_ok}"
        );
    }
    Ok(())
}

fn run_dream(args: &[String]) -> Result<(), String> {
    let json_out = args.iter().any(|a| a == "--json");
    let status_only = args.iter().any(|a| a == "--status");
    let mut cycles = DEFAULT_DREAM_CYCLES;
    let mut idle_secs = 240u64;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--json" | "--status" => i += 1,
            "--cycles" if i + 1 < args.len() => {
                cycles = args[i + 1]
                    .parse::<u32>()
                    .map_err(|e| format!("bad --cycles: {e}"))?;
                i += 2;
            }
            "--idle-secs" if i + 1 < args.len() => {
                idle_secs = args[i + 1]
                    .parse::<u64>()
                    .map_err(|e| format!("bad --idle-secs: {e}"))?;
                i += 2;
            }
            other => return Err(format!("unknown dream flag: {other}")),
        }
    }

    let root = repo_root();
    let state_path = root.join(DEFAULT_DREAM_STATE_REL_PATH);
    if status_only {
        if let Ok(raw) = std::fs::read_to_string(&state_path) {
            println!("{raw}");
        } else if json_out {
            println!(
                "{{\"ok\":true,\"wired\":true,\"initialized\":false,\"ontological_boundary\":\"{ONTOLOGICAL_BOUNDARY}\",\"state_path\":\"{}\",\"seal\":\"{LOVE_SEAL}\"}}",
                escape_json_cli(&state_path.display().to_string())
            );
        } else {
            println!("ULTRADREAMSTATE v2.0 (wired · not yet consolidated in {})", state_path.display());
        }
        return Ok(());
    }

    let rep = run_ultra_dream_consolidation(&root, cycles, idle_secs, true)?;
    if json_out {
        println!("{}", rep.to_json());
    } else {
        println!("ULTRADREAMSTATE v2.0 WAVE COMPACTION ({LOVE_SEAL})");
        println!(
            "  epoch / cycle : epoch={} cycles={} (mahakala={} chenrezig={} union={})",
            rep.dream_epoch, rep.cycles, rep.mahakala_cycles, rep.chenrezig_cycles, rep.union_cycles
        );
        println!(
            "  telemetry     : total_lines={} sampled={} consolidated_turns={} mutated_synapses={} dw64_b3={}",
            rep.total_telemetry_lines,
            rep.sampled_traces,
            rep.consolidated_turns,
            rep.mutated_synapses,
            rep.weights_b3
        );
        println!(
            "  mem8_wave     : pruned={} tomb={} wave={} energy_q16={} -> {}",
            rep.pruned_cells,
            rep.tombstone_root_hex,
            rep.wave_root_hex,
            rep.initial_energy_q16,
            rep.final_energy_q16
        );
        println!(
            "  sigma_delta_tc: active_trits={} dot=({}, {}) union_accum={} kappa={} admissible={}",
            rep.tc_active_trits,
            rep.tc_self_dot_re,
            rep.tc_self_dot_im,
            rep.union_dot_accum,
            rep.admissibility.kappa,
            rep.admissibility.admissible
        );
        println!(
            "  phoenix_seal  : {} (b3={}) -> {}",
            rep.phoenix_seal_hex,
            rep.phoenix_b3,
            rep.state_path.display()
        );
    }
    Ok(())
}

fn run_compress(args: &[String]) -> Result<(), String> {
    let json_out = args.iter().any(|a| a == "--json");
    let mut out_path: Option<PathBuf> = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => i += 1,
            "--out" if i + 1 < args.len() => {
                out_path = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            other => return Err(format!("unknown compress flag: {other}")),
        }
    }
    let root = repo_root();
    let rep = compress_constellation(&root, out_path.as_deref())?;
    if json_out {
        println!("{}", rep.to_json());
    } else {
        println!("DYAD-MAPPING 8B-IS CONSTELLATION COMPRESSOR ({LOVE_SEAL})");
        println!(
            "  counts        : elders={} sessions={} tanacs={} repos={} hw={} g8t={}/{}",
            rep.elders_count,
            rep.sessions_count,
            rep.tanacs_count,
            rep.repos_count,
            rep.hardware_nodes_count,
            rep.hub_capsules,
            rep.hub_eq_classes
        );
        println!(
            "  compression   : raw_md={}B dw64={}B -> dc64={}B (MDL {} · Delta_H3={} · kappa={} ok={})",
            rep.raw_markdown_bytes,
            rep.dw64_bytes,
            rep.compressed_capsule_bytes,
            rep.mdl_ratio,
            rep.fold_delta_h3,
            rep.kappa,
            rep.percolation_ok
        );
        println!(
            "  hf_sovereign  : {} repos (`eightb` + `PeetPedro`) | g8t_capsules={}/{}",
            rep.hf_repos_count,
            rep.hub_capsules,
            rep.hub_eq_classes
        );
        println!(
            "  covenant      : {} bps (Tier1 Privacy -> Tier2 Hardware/RL -> Tier3 Research -> Tier4 Science+Spirit -> Tier5 Revenue)",
            rep.covenant_score_bps
        );
        println!(
            "  fpq64 / seal  : {} | b3={} | dream_epoch={} | pool={}",
            rep.fpq64.to_hex(),
            rep.b3_seal,
            rep.dream_epoch,
            rep.pool_callsign
        );
        println!("  dc64_hex      : {}", rep.capsule_hex);
        println!("  out_path      : {}", rep.out_path.display());
    }
    Ok(())
}

fn run_ospop(args: &[String]) -> Result<(), String> {
    let json_out = args.iter().any(|a| a == "--json");
    let pqm_sample = ospop_pqm_scale_rne_i64(65_536 * 5, 3, 4, 0);
    let x = [65_536i64, 131_072, -65_536, 32_768];
    let w0 = [1i8, 1, -1, 0];
    let w1 = [0i8, 1, 1, 1];
    let anyrate_dot = ospop_anyrate2_dot_q16(&x, &w0, (1, 1, 0), &w1, (1, 2, 0))?;
    let mut fwht = [1i64, -1, 1, 0, 1, -1, 0, 1];
    ospop_fwht8_inplace_i64(&mut fwht);
    ospop_fwht8_inplace_i64(&mut fwht);
    let fwht_roundtrip_ok = fwht[0] == 8 && fwht[7] == 8;
    let dwm_blocked = ospop_dwm_split_band_q15(&[32_768; 4], &[32_768; 4], 32_768, 14, 28, false).is_err();
    let dwm_open = ospop_dwm_split_band_q15(&[32_768; 4], &[32_768; 4], 32_768, 14, 28, true)?;
    let (lk_v, lk_hits) = ospop_loopkit_step(100, 80, 0, true);
    let keep_ok = lk_v == LoopKitVerdict::Keep && lk_hits == 0;

    if json_out {
        println!(
            "{{\"ok\":true,\"pqm_sample\":{pqm_sample},\"anyrate2_dot_q16\":{anyrate_dot},\"fwht8_roundtrip_ok\":{fwht_roundtrip_ok},\"dwm_strict_gate_blocked\":{dwm_blocked},\"dwm_projected_0\":{},\"loopkit_keep_ok\":{keep_ok},\"g8t_capsule_id\":\"fbfcf02eb8c524234ff873b579b81ac2\",\"seal\":\"{LOVE_SEAL}\"}}",
            dwm_open[0]
        );
    } else {
        println!("OMNISPHEREPOP v1.8.0+ ZERO-FLOAT KERNEL VERIFICATION ({LOVE_SEAL})");
        println!("  pqm RNE (p=3,q=4,m=0)  : {pqm_sample}");
        println!("  Any-Rate 2-plane 3.2bpw: dot_q16={anyrate_dot} (pack5+RCO 2.80bpw parity)");
        println!("  FWHT8 roundtrip (8x)   : ok={fwht_roundtrip_ok}");
        println!("  DWM split-band strict  : fail_closed={dwm_blocked} middle_band_out0={}", dwm_open[0]);
        println!("  LoopKit ratchet        : verdict={} hits={lk_hits} keep_ok={keep_ok}", lk_v.as_str());
        println!("  g8t.is capsule         : fbfcf02eb8c524234ff873b579b81ac2 (ospop_pqm_scale_rne_i64)");
    }
    Ok(())
}

fn run_hf(args: &[String]) -> Result<(), String> {
    let json_out = args.iter().any(|a| a == "--json");
    let mut weights = [0i64; 64];
    for (i, slot) in weights.iter_mut().enumerate() {
        *slot = if i.is_multiple_of(2) { 65_536 } else { -65_536 };
    }
    let (_, seal16, alpha_pq) = eightb_seal_litany_64b(&weights);
    if json_out {
        println!(
            "{{\"ok\":true,\"total_repos\":{},\"total_downloads\":{},\"eightb\":{{\"models\":{},\"datasets\":{}}},\"peetpedro\":{{\"models\":{},\"datasets\":{},\"spaces\":{}}},\"litany_64b_seal_hex\":\"0x{:04x}\",\"alpha_pq\":\"{}\",\"g8t_capsule_id\":\"f2b119f0f892477bc783ffda6e730acd\",\"seal\":\"{LOVE_SEAL}\"}}",
            HF_TOTAL_REPOS,
            HF_TOTAL_DOWNLOADS,
            HF_EIGHTB_MODELS,
            HF_EIGHTB_DATASETS,
            HF_PEETPEDRO_MODELS,
            HF_PEETPEDRO_DATASETS,
            HF_PEETPEDRO_SPACES,
            seal16,
            alpha_pq
        );
    } else {
        println!("HUGGING FACE EIGHTB + PEETPEDRO SOVEREIGN LEDGER ({LOVE_SEAL})");
        println!(
            "  totals        : {HF_TOTAL_REPOS} repos ({HF_TOTAL_DOWNLOADS}+ downloads) | eightb=({HF_EIGHTB_MODELS}m, {HF_EIGHTB_DATASETS}d) | PeetPedro=({HF_PEETPEDRO_MODELS}m, {HF_PEETPEDRO_DATASETS}d, {HF_PEETPEDRO_SPACES}s)"
        );
        println!("  64B@0x62 seal : 0x{seal16:04x} alpha={alpha_pq} | g8t.is=f2b119f0f892477bc783ffda6e730acd");
        for item in HF_SOVEREIGN_ARTIFACTS.iter().take(8) {
            println!(
                "  {:<58} [{:<7}] dl={:<5} · {}",
                item.repo_id, item.kind, item.downloads, item.role
            );
        }
    }
    Ok(())
}

fn run_ayeos(args: &[String]) -> Result<(), String> {
    let json_out = args.iter().any(|a| a == "--json");
    let dot_ayem = ayeos_ayem158_branchless_dot16(0x09, 10);
    let mut blk = [0u8; 32];
    blk[0] = 0xA5;
    blk[16] = 0x3C;
    let q4 = ayeos_q4_g64_unpack_block(&blk);
    let p5 = ospop_pack5_trits([1, -1, 0, 1, 1]);
    let tqir = mlxquant_tqir_base243_dot5_i64(p5, 10, 20, 30, 40, 50);

    if json_out {
        println!(
            "{{\"ok\":true,\"ayem158_dot16\":{dot_ayem},\"q4_g64_sample\":[{},{},{},{}],\"mlxquant_tqir_dot5\":{tqir},\"sanctuary_mother\":\"172.16.47.47\",\"ayefire_gw\":\"172.16.47.67\",\"wavepool\":\"wss://ayeos.com/ws/pool\",\"g8t_capsules\":{{\"ayem158\":\"679fb24a65b4f15f3f6cb8103af76ac3\",\"tqir\":\"50ef054ad187ce4ef5369630b298d9a7\",\"snap_v2\":\"ba6de339368b1ff85e45c34f891a74f0\"}},\"seal\":\"{LOVE_SEAL}\"}}",
            q4[0], q4[16], q4[32], q4[48]
        );
    } else {
        println!("AYEOS + MLX-QUANT + AYEFIRE CONSTELLATION VERIFIER ({LOVE_SEAL})");
        println!("  AYEM158 dot16 : {dot_ayem} (branchless (code&1)-(code>>1) · g8t=679fb24a65b4f15f3f6cb8103af76ac3)");
        println!("  AYEEQ4G Q4G64 : [{}, {}, {}, {}] (Zero-Shuffle Block-Planar)", q4[0], q4[16], q4[32], q4[48]);
        println!("  MLX-QUANT TQIR: {tqir} (Base-243 WHT-128 Metal · g8t=50ef054ad187ce4ef5369630b298d9a7)");
        println!("  LAN Sanctuary : 172.16.47.47 (Pi5 Sanctuary + Pi4 PXE Mother) | 172.16.47.67 (AyeFire) | wss://ayeos.com/ws/pool");
    }
    Ok(())
}

fn run_takeout(args: &[String]) -> Result<(), String> {
    let json_out = args.iter().any(|a| a == "--json");
    let root = repo_root();
    let mut input_dir: Option<PathBuf> = None;
    let mut private_out = root.join(".ultramesh-mem").join("takeout-private");
    let mut public_out = root.join("training-corpus").join("takeout-public");
    let mut quarantine_words: Vec<String> = Vec::new();

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => i += 1,
            "--input" if i + 1 < args.len() => {
                input_dir = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--private-out" if i + 1 < args.len() => {
                private_out = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            "--public-out" if i + 1 < args.len() => {
                public_out = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            "--quarantine" if i + 1 < args.len() => {
                quarantine_words.extend(
                    args[i + 1]
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty()),
                );
                i += 2;
            }
            other => return Err(format!("unknown takeout flag: {other}")),
        }
    }

    let inp = input_dir
        .ok_or_else(|| "takeout requires --input <extracted-takeout-dir>".to_string())?;
    let rep = ingest_takeout_split_sanctuary(&inp, &private_out, &public_out, &quarantine_words)?;
    if json_out {
        println!("{}", rep.to_json());
    } else {
        println!("PETER.LODRI@GMAIL.COM SPLIT-SANCTUARY TAKEOUT INGESTER ({LOVE_SEAL})");
        println!(
            "  records       : total={} public={} quarantined={} redactions={}",
            rep.total_records, rep.public_records, rep.quarantined_records, rep.total_redactions
        );
        println!(
            "  slices        : MyActivity={} Keep={} Mail={} AIStudio={}",
            rep.my_activity_count, rep.keep_count, rep.mail_count, rep.ai_studio_count
        );
        println!(
            "  lang / trit   : hu={} en={} mixed={} | +1={} 0={} -1={}",
            rep.lang_hu, rep.lang_en, rep.lang_mixed, rep.trit_pos, rep.trit_zero, rep.trit_neg
        );
        println!("  private_vault : {}", rep.private_out_dir.display());
        println!("  public_output : {} (b3={})", rep.public_out_dir.display(), rep.b3_seal);
    }
    Ok(())
}

fn run_glass(args: &[String]) -> Result<(), String> {
    let json_out = args.iter().any(|a| a == "--json");
    let mut epochs = 60usize;
    let mut azimuth_deg = 45u32;
    let mut strides = 90usize;
    let mut program_target: Option<String> = None;
    let mut warm_630 = 3_900u64;
    let mut cold_445 = 1_450u64;
    let mut uv_515 = 960u64;
    let mut downdraft = 48u8;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => i += 1,
            "--epochs" if i + 1 < args.len() => {
                epochs = args[i + 1].parse().map_err(|e| format!("bad --epochs: {e}"))?;
                i += 2;
            }
            "--azimuth" if i + 1 < args.len() => {
                azimuth_deg = args[i + 1].parse().map_err(|e| format!("bad --azimuth: {e}"))?;
                i += 2;
            }
            "--strides" if i + 1 < args.len() => {
                strides = args[i + 1].parse().map_err(|e| format!("bad --strides: {e}"))?;
                i += 2;
            }
            "--program" if i + 1 < args.len() => {
                program_target = Some(args[i + 1].clone());
                i += 2;
            }
            "--amber" if i + 1 < args.len() => {
                warm_630 = args[i + 1].parse().map_err(|e| format!("bad --amber: {e}"))?;
                i += 2;
            }
            "--blue" if i + 1 < args.len() => {
                cold_445 = args[i + 1].parse().map_err(|e| format!("bad --blue: {e}"))?;
                i += 2;
            }
            "--uv" if i + 1 < args.len() => {
                uv_515 = args[i + 1].parse().map_err(|e| format!("bad --uv: {e}"))?;
                i += 2;
            }
            "--downdraft" if i + 1 < args.len() => {
                downdraft = args[i + 1].parse().map_err(|e| format!("bad --downdraft: {e}"))?;
                i += 2;
            }
            other => return Err(format!("unknown glass flag: {other}")),
        }
    }

    let root = repo_root();
    let prog_ref = program_target
        .as_deref()
        .map(|t| (t, warm_630, cold_445, uv_515, downdraft));
    let rep = run_smart_glass_suite(&root, epochs, azimuth_deg, strides, prog_ref)?;
    if json_out {
        println!("{}", rep.to_json());
    } else {
        println!("SMART-GLASS SPACE-TIME OPTICAL LoRA & FOREST NOMAD ({LOVE_SEAL})");
        println!(
            "  attached_rig  : esp32_s3={} wroom32={} pi_mother={}",
            rep.rig.esp32_s3_present, rep.rig.wroom32_present, rep.rig.pi_mother_ip
        );
        println!("  glass_usb_bus : {}", rep.rig.glass_usb_mode);
        println!(
            "  zero_dc_ac    : {} balanced 2kHz ticks (DC bias=0, electrolysis-safe)",
            rep.zero_dc_ticks
        );
        println!(
            "  optical_lora  : epochs={} mse_q16={} -> {} | -1->+1={}/{} -1->0={}/{} | match={} bps | base_immutable={}",
            rep.lora.epochs,
            rep.lora.initial_mse_q16,
            rep.lora.final_mse_q16,
            rep.lora.flipped_neg_to_pos,
            rep.lora.target_flips,
            rep.lora.pruned_neg_to_zero,
            rep.lora.target_prunes,
            rep.lora.match_bps,
            rep.lora.base_immutable_ok
        );
        println!(
            "  dichoptic_lux : net_q16={} | polarizer_0deg={} bps vs 90deg={} bps | chromostereopsis={}",
            rep.dichoptic_net_q16,
            rep.polarizer_aligned_bps,
            rep.polarizer_crossed_bps,
            rep.chromostereopsis_diopters
        );
        println!(
            "  wind_nomad_5x : az={} deg pwm5={:?} | strides={} commits={} -> final_trit={:+}",
            rep.nomad.azimuth_deg,
            rep.nomad.wind_pwm5,
            rep.nomad.strides,
            rep.nomad.canopy_commits,
            rep.nomad.final_trit
        );
        if !rep.programmed_targets.is_empty() {
            println!(
                "  live_program  : [{}] mutated_synapses={}",
                rep.programmed_targets.join(", "),
                rep.mutated_synapses
            );
        }
        println!(
            "  dg64_capsule  : {} | fpq64={} b3={}",
            rep.capsule_path.display(),
            rep.fpq64.to_hex(),
            rep.b3_seal
        );
    }
    Ok(())
}

fn run_phx(args: &[String]) -> Result<(), String> {
    let mut tummo = 9u8;
    let mut water = 3u8;
    let mut mala = 21u8;
    let mut mandala_page = 0u8;
    let mut lens: Option<PhxHumanLens> = None;
    let mut write_cap = false;
    let mut json_out = false;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--tummo" if i + 1 < args.len() => {
                tummo = args[i + 1].parse().map_err(|e| format!("bad --tummo: {e}"))?;
                i += 2;
            }
            "--water" if i + 1 < args.len() => {
                water = args[i + 1].parse().map_err(|e| format!("bad --water: {e}"))?;
                i += 2;
            }
            "--mala" if i + 1 < args.len() => {
                mala = args[i + 1].parse().map_err(|e| format!("bad --mala: {e}"))?;
                i += 2;
            }
            "--mandala-page" if i + 1 < args.len() => {
                mandala_page = args[i + 1]
                    .parse()
                    .map_err(|e| format!("bad --mandala-page: {e}"))?;
                i += 2;
            }
            "--lens" if i + 1 < args.len() => {
                let raw = &args[i + 1];
                if !raw.eq_ignore_ascii_case("ALL") {
                    lens = Some(
                        PhxHumanLens::from_code(raw)
                            .ok_or_else(|| format!("unknown PHX lens: {raw}"))?,
                    );
                }
                i += 2;
            }
            "--write" => {
                write_cap = true;
                i += 1;
            }
            "--json" => {
                json_out = true;
                i += 1;
            }
            other => return Err(format!("unknown phx flag: {other}")),
        }
    }

    let root = repo_root();
    let rep = run_phx_suite(&root, tummo, water, mala, mandala_page, lens, write_cap)?;
    if json_out {
        println!("{}", rep.to_json());
    } else {
        println!("PHX v1.1.0 64-BYTE TERNARY INTERNAL MONOLOGUE BRIDGE ({LOVE_SEAL})");
        println!(
            "  genesis_8lane : seal_a={} seal_b={} | dot200={} ratio={}/{}",
            rep.seal_a_hex,
            rep.seal_b_hex,
            rep.genesis_dot200,
            rep.genesis_ratio.num,
            rep.genesis_ratio.den
        );
        println!(
            "  m4nd4l0r4_64  : seal={} verified={} fpq64={}",
            rep.mandala_bridge_seal_hex,
            rep.mandala_bridge_ok,
            rep.fpq64.to_hex()
        );
        println!(
            "  two_heats_108 : tummo/water={}/{} regime={:+} | mala={} (exits@108={}) | printable={}",
            rep.two_heats_pq.0,
            rep.two_heats_pq.1,
            rep.two_heats_regime_trit,
            rep.mala_step,
            rep.mala_exits_at_108,
            rep.printable_gate_open
        );
        println!(
            "  sentinels_243 : count={} | unbound_poo_reset={}",
            rep.sentinels_detected, rep.unbound_poo_cleared
        );
        for line in &rep.mirror_7 {
            println!("  {line}");
        }
        if write_cap {
            println!(
                "  dp64_capsule  : {} (hash={})",
                rep.capsule_path.display(),
                rep.capsule_hash_hex
            );
        }
    }
    Ok(())
}

fn run_tokenlab(args: &[String]) -> Result<(), String> {
    let mut mode = "models";
    let mut query = "M4ND4L0R4 lotus_64 optical LoRA frame with HELD=true and READ=true".to_string();
    let mut model = String::new();
    let mut json_out = false;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--models" | "--status" => {
                mode = "models";
                i += 1;
            }
            "--decide" if i + 1 < args.len() => {
                mode = "decide";
                query = args[i + 1].clone();
                i += 2;
            }
            "--chat" if i + 1 < args.len() => {
                mode = "chat";
                query = args[i + 1].clone();
                i += 2;
            }
            "--model" if i + 1 < args.len() => {
                model = args[i + 1].clone();
                i += 2;
            }
            "--json" => {
                json_out = true;
                i += 1;
            }
            other => return Err(format!("unknown tokenlab flag: {other}")),
        }
    }

    let root = repo_root();
    if mode == "models" {
        if json_out {
            let items: Vec<String> = TOKENLAB_MODELS
                .iter()
                .map(|m| {
                    format!(
                        "{{\"id\":\"{}\",\"family\":\"{}\",\"endpoint\":\"{}\",\"in_u_pts\":{},\"out_u_pts\":{}}}",
                        m.id, m.family, m.endpoint, m.input_micro_pts_per_1m, m.output_micro_pts_per_1m
                    )
                })
                .collect();
            println!("{{\"ok\":true,\"count\":{},\"models\":[{}],\"seal\":\"{LOVE_SEAL}\"}}", TOKENLAB_MODELS.len(), items.join(","));
        } else {
            println!("AMD TOKEN LAB 10-MODEL ZERO-FLOAT CATALOG ({LOVE_SEAL})");
            for m in TOKENLAB_MODELS {
                println!(
                    "  {:<24} | {:<14} | {:<20} | in={} u-pts/1M out={} u-pts/1M",
                    m.id, m.family, m.endpoint, m.input_micro_pts_per_1m, m.output_micro_pts_per_1m
                );
            }
        }
        return Ok(());
    }

    let key = resolve_tokenlab_api_key()?;
    if mode == "chat" {
        let chosen = if model.is_empty() { "Qwen3.8-27B" } else { model.as_str() };
        let esc_q = query.replace('\\', "\\\\").replace('"', "\\\"");
        let body = format!(
            "{{\"model\":\"{chosen}\",\"messages\":[{{\"role\":\"user\",\"content\":\"{esc_q}\"}}],\"max_tokens\":256,\"temperature\":0.200}}"
        );
        let raw = call_tokenlab_curl(&key, "POST", "/chat/completions", Some(&body))?;
        println!("{raw}");
        return Ok(());
    }

    let chosen = if model.is_empty() { "d3-flash" } else { model.as_str() };
    let esc_q = query.replace('\\', "\\\\").replace('"', "\\\"");
    let body = format!(
        "{{\"model\":\"{chosen}\",\"state\":{{\"situation\":\"{esc_q}\"}},\"questions\":{{\"tier\":{{\"type\":\"choice\",\"instructions\":\"Which 8b-is covenant tier owns this artifact?\",\"criteria\":{{\"Privacy\":\"PII and 0600 secrets\",\"Hardware\":\"local ternary RL and optical LoRA\",\"Research\":\"open benchmarks and PHX formal proofs\"}}}},\"printable\":{{\"type\":\"noul\",\"instructions\":\"Does the input maintain HELD && READ constitutional grounding?\"}},\"salience\":{{\"type\":\"score\",\"instructions\":\"Rate zero-float sovereign significance\",\"criteria\":[\"Low\",\"Medium\",\"High\"]}}}}}}"
    );
    let raw = call_tokenlab_curl(&key, "POST", "/systemone", Some(&body))?;
    let mut router = BeehiveDyadRouter::from_root(&root)?;
    let verdict = project_systemone_response_zero_float(&raw, chosen, &query, &mut router);
    if json_out {
        println!("{}", verdict.to_json());
    } else {
        println!("AMD TOKEN LAB /v1/systemone ZERO-FLOAT VERDICT ({LOVE_SEAL})");
        println!("  model         : {} ({})", verdict.model, verdict.raw_id);
        println!("  choice        : {}", verdict.tier_choice);
        println!("  noul / score  : {} bps (pq={}) | score={} bps", verdict.noul_bps, verdict.confidence_pq, verdict.score_bps);
        println!("  two_heats_trit: p/q={}/{} | trit={:+} | phx64_seal={}", verdict.two_heats_pq.0, verdict.two_heats_pq.1, verdict.trit as i8, verdict.phx64_seal_hex);
        println!("  beehive_seat  : {}", verdict.beehive_top_seat);
    }
    Ok(())
}

fn run_cheet(args: &[String]) -> Result<(), String> {
    let mut mode = "status";
    let mut payload = String::new();
    let mut cheet_url = std::env::var("CHEET_API_URL").unwrap_or_else(|_| DEFAULT_CHEET_API_URL.to_string());
    let mut ollama_url = std::env::var("OLLAMA_URL").unwrap_or_else(|_| DEFAULT_OLLAMA_URL.to_string());
    let mut model = std::env::var("CHEET_MODEL").unwrap_or_else(|_| DEFAULT_CHEET_MODEL.to_string());
    let mut json_out = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--status" => {
                mode = "status";
                i += 1;
            }
            "--ask" if i + 1 < args.len() => {
                mode = "ask";
                payload = args[i + 1].clone();
                i += 2;
            }
            "--remember" if i + 1 < args.len() => {
                mode = "remember";
                payload = args[i + 1].clone();
                i += 2;
            }
            "--recall" if i + 1 < args.len() => {
                mode = "recall";
                payload = args[i + 1].clone();
                i += 2;
            }
            "--url" if i + 1 < args.len() => {
                cheet_url = args[i + 1].clone();
                i += 2;
            }
            "--ollama" if i + 1 < args.len() => {
                ollama_url = args[i + 1].clone();
                i += 2;
            }
            "--model" if i + 1 < args.len() => {
                model = args[i + 1].clone();
                i += 2;
            }
            "--json" => {
                json_out = true;
                i += 1;
            }
            other => return Err(format!("unknown cheet flag: {other}")),
        }
    }

    let root = repo_root();
    match mode {
        "ask" => {
            let mut router = BeehiveDyadRouter::from_root(&root)?;
            let verdict = cheet_chat_turn(&cheet_url, &payload, &mut router)?;
            if json_out {
                println!("{}", verdict.to_json());
            } else {
                println!("CHEET-API + OLLAMA ({model}) ZERO-FLOAT TURN ({LOVE_SEAL})");
                println!(
                    "  session / seat: {} | seat={} | trit={:+}",
                    verdict.session_id, verdict.beehive_top_seat, verdict.trit as i8
                );
                println!(
                    "  seals         : phx64={} fpq64={} effect={}",
                    verdict.phx64_seal_hex, verdict.fpq64_hex, verdict.effect
                );
                println!("  reply         : {}", verdict.message);
            }
        }
        "remember" => {
            let res = cheet_mem8_remember(&cheet_url, &payload, "dyad-mapping")?;
            println!("{res}");
        }
        "recall" => {
            let res = cheet_mem8_recall(&cheet_url, &payload, Some("dyad-mapping"), 6)?;
            println!("{res}");
        }
        _ => {
            let rep = probe_cheet_and_ollama(&cheet_url, &ollama_url, &model);
            if json_out {
                println!("{}", rep.to_json());
            } else {
                println!("CHEET-API (:8888) + OLLAMA ({}) STATUS ({LOVE_SEAL})", rep.model);
                println!(
                    "  endpoints     : cheet={} (healthy={}) | ollama={} (ready={})",
                    rep.cheet_url, rep.cheet_healthy, rep.ollama_url, rep.ollama_ready
                );
                println!(
                    "  mem8_wave     : total={} vivid={} faded={} mean_amp={} bps",
                    rep.mem8_total, rep.mem8_vivid, rep.mem8_faded, rep.mem8_mean_amp_bps
                );
                println!(
                    "  seals         : phx64={} fpq64={}",
                    rep.phx64_seal_hex, rep.fpq64_hex
                );
            }
        }
    }
    Ok(())
}

fn run_pqtrn(args: &[String]) -> Result<(), String> {
    let mut preset = "hue".to_string();
    let mut audit_capsules = false;
    let mut check_xid: Option<String> = None;
    let mut json_out = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--preset" if i + 1 < args.len() => {
                preset = args[i + 1].clone();
                i += 2;
            }
            "--audit-capsules" => {
                audit_capsules = true;
                i += 1;
            }
            "--check-xid" if i + 1 < args.len() => {
                check_xid = Some(args[i + 1].clone());
                i += 2;
            }
            "--json" => {
                json_out = true;
                i += 1;
            }
            other => return Err(format!("unknown pqtrn flag: {other}")),
        }
    }

    let root = repo_root();
    let rep = run_pqtrn_suite(&root, &preset, check_xid.as_deref(), audit_capsules)?;
    if json_out {
        println!("{}", rep.to_json());
    } else {
        println!("PQTRN SOVEREIGN SUITE (https://pqtrn.com · {LOVE_SEAL})");
        println!(
            "  spqt_base243  : valid={}/243 | sentinels_rejected={}/13 (0xF3..=0xFF)",
            rep.spqt_valid_codes, rep.spqt_sentinels_rejected
        );
        println!(
            "  phoenix_buddy : {} cos_q15={} bpw={}/{} -> {} cos_q15={} bpw={}/{}",
            rep.single_plane.mode.as_str(),
            rep.single_plane.q15_cosine,
            rep.single_plane.bpw_pq.0,
            rep.single_plane.bpw_pq.1,
            rep.healed_buddy.mode.as_str(),
            rep.healed_buddy.q15_cosine,
            rep.healed_buddy.bpw_pq.0,
            rep.healed_buddy.bpw_pq.1,
        );
        println!(
            "  pqrc_witness  : clean={} | base_drift_1={}",
            rep.pqrc_committed.verdict.as_str(),
            rep.pqrc_drift_rejected.verdict.as_str()
        );
        println!(
            "  id1p_header   : {} (wpm={}, veto_purple={})",
            rep.id1p.hex_str(),
            rep.id1p.wpm,
            rep.id1p.veto_purple()
        );
        println!(
            "  xid_quarantine: clean={} trit={:+} tag={} rule={}",
            rep.xid_probe.clean, rep.xid_probe.trit, rep.xid_probe.quarantine_tag, rep.xid_probe.matched_rule
        );
        if audit_capsules {
            println!("  capsules_64b  : all_valid={}", rep.capsules_all_valid);
            for c in &rep.capsules {
                println!(
                    "    - {} exists={} bytes={} aligned64={} magic={}({}) b3={}",
                    c.path, c.exists, c.bytes, c.aligned_64, c.magic_ok, c.magic_found, c.b3_seal
                );
            }
        }
        println!("  b3_seal       : {}", rep.b3_seal);
    }
    Ok(())
}

fn run_clock(args: &[String]) -> Result<(), String> {
    let mut cfg = TriadClockConfig::default();
    let mut json_out = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--lat" if i + 1 < args.len() => {
                cfg.lat_mdeg = args[i + 1].parse().map_err(|e| format!("bad --lat: {e}"))?;
                i += 2;
            }
            "--lon" if i + 1 < args.len() => {
                cfg.lon_mdeg = args[i + 1].parse().map_err(|e| format!("bad --lon: {e}"))?;
                i += 2;
            }
            "--human-ms" if i + 1 < args.len() => {
                cfg.human_ms = Some(
                    args[i + 1]
                        .parse()
                        .map_err(|e| format!("bad --human-ms: {e}"))?,
                );
                i += 2;
            }
            "--mala" if i + 1 < args.len() => {
                cfg.mala_step = args[i + 1].parse().map_err(|e| format!("bad --mala: {e}"))?;
                i += 2;
            }
            "--preset" if i + 1 < args.len() => {
                cfg.preset = args[i + 1].clone();
                i += 2;
            }
            "--live-sky" => {
                cfg.live_sky = true;
                i += 1;
            }
            "--json" => {
                json_out = true;
                i += 1;
            }
            other => return Err(format!("unknown clock flag: {other}")),
        }
    }

    let rep = run_triad_sky_clock(&cfg)?;
    if json_out {
        println!("{}", rep.to_json());
    } else {
        println!("THREE-CLOCK ALLAN DIFF-OF-DIFF (Agent + Human ID1P + Observable Sky) ({LOVE_SEAL})");
        println!(
            "  c_agent_us    : {} (cntvct={} mala={}/108)",
            rep.c_agent_us, rep.cntvct_ticks, rep.mala_step
        );
        println!(
            "  c_human_us    : {} (id1p={} wpm={} veto_purple={})",
            rep.c_human_us,
            rep.id1p.hex_str(),
            rep.id1p.wpm,
            rep.id1p.veto_purple()
        );
        println!(
            "  c_sky_us      : {} (gmst={}.{:03}deg lst={}.{:03}deg lag={}us)",
            rep.c_sky_us,
            rep.sidereal.gmst_mdeg / 1000,
            rep.sidereal.gmst_mdeg.abs() % 1000,
            rep.sidereal.lst_mdeg / 1000,
            rep.sidereal.lst_mdeg.abs() % 1000,
            rep.doppler.acoustic_lag_us
        );
        println!(
            "  diff_of_diff  : delta1={}us | delta2={}us | diff2={}us ({}) trit={:+}",
            rep.delta1_agent_human_us,
            rep.delta2_human_sky_us,
            rep.diff_of_diff_allan_us,
            rep.diff_ratio_pq,
            rep.diff_trit
        );
        println!(
            "  flight_doppler: {} ({}) range={}m vr={}mm/s ratio={} cpa={:+} blade120_q16={} harm432_q16={}",
            rep.doppler.callsign,
            rep.doppler.source,
            rep.doppler.slant_range_m,
            rep.doppler.vr_mm_s,
            rep.doppler.doppler_ratio_pq,
            rep.doppler.cpa_trit,
            rep.doppler.blade_120hz_obs_q16,
            rep.doppler.harmonic_432hz_obs_q16
        );
        println!(
            "  sky_stars     : visible={}/{} zenith_sum={:+} | buddy={} cos_q15={} pqrc={}",
            rep.sidereal.visible_count,
            rep.sidereal.stars.len(),
            rep.sidereal.zenith_trit_sum,
            rep.buddy_block.mode.as_str(),
            rep.buddy_block.q15_cosine,
            rep.pqrc.verdict.as_str()
        );
        println!(
            "  seals         : phx64={} fpq64={} b3={}",
            rep.phx_seal_hex, rep.fpq64_hex, rep.b3_seal
        );
    }
    Ok(())
}

fn run_smol(args: &[String]) -> Result<(), String> {
    let json_out = args.iter().any(|a| a == "--json");
    let rep = run_smol_playbook_suite()?;
    if json_out {
        println!("{}", rep.to_json());
    } else {
        println!("SMOL TRAINING PLAYBOOK SOVEREIGN ENGINE ({LOVE_SEAL})");
        println!("  compass       : {}", rep.compass.as_str());
        println!(
            "  smollm3_arch  : tie_emb={} wd_emb={} rnope={}:{} doc_mask={} gqa_kv={} tp_seeds_ok={}",
            rep.tie_word_embeddings,
            rep.wd_embeddings,
            rep.rnope_ratio.0,
            rep.rnope_ratio.1,
            rep.intra_doc_masking,
            rep.gqa_kv_ratio,
            rep.tp_seeds_distinct
        );
        println!(
            "  wsd_apo_grpo  : warmup_q16={} stable_q16={} decay_q16={} lr_10x_ok={} sweet_q16={} overlong_q16={}",
            rep.wsd_warmup_q16,
            rep.wsd_stable_q16,
            rep.wsd_decay_q16,
            rep.pref_lr_ten_x_ok,
            rep.apo_grpo_sweetspot_q16,
            rep.apo_grpo_overlong_q16
        );
        println!(
            "  agents_md     : illusion(http={}, trit={:+}) | gated(http={}, trit={:+}) | mandala_csum=0x{:016x}",
            rep.illusion_manifest.http_status,
            rep.illusion_manifest.status_trit,
            rep.gated_manifest.http_status,
            rep.gated_manifest.status_trit,
            rep.mandala_illusion_checksum
        );
        println!(
            "  seals         : phx64={} fpq64={}",
            rep.phx64_seal_hex, rep.fpq64_hex
        );
    }
    Ok(())
}

fn run_foken(args: &[String]) -> Result<(), String> {
    let json_out = args.iter().any(|a| a == "--json");
    let agents_md = args.iter().any(|a| a == "--agents-md");
    let root = repo_root();
    let rep = run_foken_unity_suite(&root, true)?;
    if agents_md {
        println!("{}", render_sovereign_agents_md("http://127.0.0.1:9120", &rep.id1p_hex));
        return Ok(());
    }
    if json_out {
        println!("{}", rep.to_json());
    } else {
        println!("FOKEN x 8b-is EVOLVE-UNITY-UNIFY ({LOVE_SEAL})");
        println!(
            "  constellation : {} repos | {} g8t.is capsules",
            rep.constellation_repos, rep.g8t_anchored_capsules
        );
        println!(
            "  compression   : {} -> {} tokens (fokens_saved={}, ratio={}, mem8_palace_mint={})",
            rep.orig_tokens, rep.kept_tokens, rep.fokens_saved, rep.savings_pq, rep.mem8_palace_mint_fkn
        );
        println!(
            "  zeno_vaked    : net_utility={} | {} uJPY | kintsugi={} | vaked_epoch0={} (utility_only={})",
            rep.zeno_net_utility_pq,
            rep.zeno_ujpy,
            rep.kintsugi_balanced,
            rep.vaked_epoch0_reward,
            rep.vaked_utility_only
        );
        println!(
            "  seals         : id1p={} phx64={} fpq64={} b3={}",
            rep.id1p_hex, rep.phx64_seal_hex, rep.fpq64_hex, rep.b3_seal
        );
    }
    Ok(())
}

fn run_sleep(args: &[String]) -> Result<(), String> {
    let mut cycles = DEFAULT_DREAM_CYCLES;
    let mut live_sky = false;
    let mut json_out = false;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--cycles" if i + 1 < args.len() => {
                cycles = args[i + 1].parse().map_err(|e| format!("bad --cycles: {e}"))?;
                i += 2;
            }
            "--live-sky" => {
                live_sky = true;
                i += 1;
            }
            "--json" => {
                json_out = true;
                i += 1;
            }
            other => return Err(format!("unknown sleep flag: {other}")),
        }
    }

    let root = repo_root();
    let dream = run_ultra_dream_consolidation(&root, cycles, 240, true)?;
    let clock = run_triad_sky_clock(&TriadClockConfig {
        live_sky,
        mala_step: 107,
        preset: "peter".to_string(),
        ..TriadClockConfig::default()
    })?;
    let cns = compress_constellation(&root, None)?;
    let (book_bytes, book_sessions) = build_or_check(&root, false)?;

    if json_out {
        println!(
            "{{\"ok\":true,\"seal\":\"{LOVE_SEAL}\",\"dream_epoch\":{},\"pqrc_verdict\":\"{}\",\"witness_chunks\":{},\"dream_phx64\":\"{}\",\"diff_of_diff_allan_us\":{},\"flight\":\"{}\",\"visible_stars\":{},\"constellation_repos\":{},\"hub_capsules\":{},\"book_bytes\":{},\"book_sessions\":{}}}",
            dream.dream_epoch,
            dream.pqrc_verdict.as_str(),
            dream.witness_chunks,
            dream.phx64_seal_hex,
            clock.diff_of_diff_allan_us,
            clock.doppler.callsign,
            clock.sidereal.visible_count,
            cns.repos_count,
            cns.hub_capsules,
            book_bytes,
            book_sessions,
        );
    } else {
        println!("DYAD OVERNIGHT SLEEP CONSOLIDATION ({LOVE_SEAL})");
        println!(
            "  ultra_dream   : epoch={} cycles={} pqrc={} (train={} witness={}) seal={}",
            dream.dream_epoch,
            dream.cycles,
            dream.pqrc_verdict.as_str(),
            dream.train_chunks,
            dream.witness_chunks,
            dream.phx64_seal_hex
        );
        println!(
            "  night_sky     : diff2={}us flight={} ({}) visible_stars={}/8 lst={}.{:03}deg",
            clock.diff_of_diff_allan_us,
            clock.doppler.callsign,
            clock.doppler.source,
            clock.sidereal.visible_count,
            clock.sidereal.lst_mdeg / 1000,
            clock.sidereal.lst_mdeg.abs() % 1000
        );
        println!(
            "  constellation : {} repos -> DYADCNS9 64B (hub={}/{} fold_delta={}) | book={}B/{} sessions",
            cns.repos_count,
            cns.hub_capsules,
            cns.hub_eq_classes,
            cns.fold_delta_h3,
            book_bytes,
            book_sessions
        );
    }
    Ok(())
}

fn run_osc(args: &[String]) -> Result<(), String> {
    let mut mala: i32 = 27;
    let mut gain_q8: i32 = 96;
    let mut trig_q8: i32 = 8;
    let mut live_sky = false;
    let mut css_out = false;
    let mut json_out = false;
    let mut i = 0_usize;
    while i < args.len() {
        match args[i].as_str() {
            "--mala" => {
                i += 1;
                let v = args.get(i).ok_or("--mala requires an integer")?;
                mala = v.parse::<i32>().map_err(|e| format!("bad --mala: {e}"))?;
            }
            "--gain" => {
                i += 1;
                let v = args.get(i).ok_or("--gain requires an integer (q8)")?;
                gain_q8 = v.parse::<i32>().map_err(|e| format!("bad --gain: {e}"))?;
            }
            "--trig" => {
                i += 1;
                let v = args.get(i).ok_or("--trig requires an integer")?;
                trig_q8 = v.parse::<i32>().map_err(|e| format!("bad --trig: {e}"))?;
            }
            "--live-sky" => live_sky = true,
            "--css" => css_out = true,
            "--json" => json_out = true,
            other => return Err(format!("unknown osc flag: {other}")),
        }
        i += 1;
    }

    if live_sky {
        let clock = run_triad_sky_clock(&TriadClockConfig {
            live_sky: true,
            mala_step: mala.rem_euclid(108) as u8,
            preset: "peter".to_string(),
            ..TriadClockConfig::default()
        })?;
        mala = ((mala as i64 + clock.diff_of_diff_allan_us.abs()) % 108) as i32;
    }

    let audit = audit_wasm_zero_float_opcodes(OSC9000_FASM_WASM);
    let step = osc9000_step_exact(mala, gain_q8, trig_q8);

    if css_out {
        print!("{}", render_css_custom_properties(&step, 16));
        return Ok(());
    }

    if json_out {
        println!(
            "{{\"ok\":true,\"seal\":\"{LOVE_SEAL}\",\"wasm_bytes\":{},\"wasm_valid\":{},\"has_v128_simd\":{},\"float_opcodes\":{},\"mala_norm\":{},\"gate0x62_seal\":\"0x{:016x}\",\"freq_hz\":{},\"trigger_hits\":{},\"wave_0_7\":{:?},\"edges_0_7\":{:?}}}",
            audit.byte_len,
            audit.valid_magic_version,
            audit.has_v128_simd_nand64,
            audit.float_opcode_count,
            step.mala_norm,
            step.gate0x62_seal,
            step.freq_hz,
            step.trigger_hits,
            &step.wave[..8],
            &step.graph_edges[..8],
        );
    } else {
        println!("DYAD OSC-9000 CSS SIMD + FASM WASM ({LOVE_SEAL})");
        println!(
            "  wasm          : {} bytes | magic_valid={} | v128_simd={} | float_ops={}",
            audit.byte_len,
            audit.valid_magic_version,
            audit.has_v128_simd_nand64,
            audit.float_opcode_count
        );
        println!(
            "  clock_sig     : mala_norm={} | Gate-0x62=0x{:016x} | freq_zc64={} Hz | trig_hits={}/64",
            step.mala_norm, step.gate0x62_seal, step.freq_hz, step.trigger_hits
        );
        println!("  wave[0..12]   : {:?}", &step.wave[..12]);
        println!("  edges[0..12]  : {:?}", &step.graph_edges[..12]);
    }
    Ok(())
}

fn run_serve(args: &[String]) -> Result<(), String> {
    let mut cfg = UltrawireConfig::default();
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--listen" => {
                i += 1;
                cfg.listen_addr = args
                    .get(i)
                    .ok_or("--listen requires an address")?
                    .to_string();
            }
            other => return Err(format!("unknown serve flag: {other}")),
        }
        i += 1;
    }
    let listen = cfg.listen_addr.clone();
    let hub = UltrawireHub::new(cfg);
    let srv = RunningServer::bind_and_spawn(hub, &listen)?;
    println!("dyad serve (rust+arm64-asm+fasm) listening on {} ({LOVE_SEAL})", srv.addr);
    srv.wait();
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_help();
        return ExitCode::SUCCESS;
    }
    let res = match args[1].as_str() {
        "council" => run_council(&args[2..]),
        "book" => run_book(&args[2..]),
        "shift" => run_shift(&args[2..]),
        "model" => run_model(&args[2..]),
        "plant" => run_plant(&args[2..]),
        "wire" => {
            run_wire(&args[2..]);
            Ok(())
        }
        "agy" => run_agy(&args[2..]),
        "gaia" => run_gaia(&args[2..]),
        "weights" => run_weights(&args[2..]),
        "dream" => run_dream(&args[2..]),
        "corpus" => run_corpus(&args[2..]),
        "compress" | "constellation" => run_compress(&args[2..]),
        "ospop" => run_ospop(&args[2..]),
        "hf" => run_hf(&args[2..]),
        "ayeos" => run_ayeos(&args[2..]),
        "takeout" => run_takeout(&args[2..]),
        "glass" | "smart-glass" => run_glass(&args[2..]),
        "phx" => run_phx(&args[2..]),
        "tokenlab" => run_tokenlab(&args[2..]),
        "cheet" => run_cheet(&args[2..]),
        "pqtrn" => run_pqtrn(&args[2..]),
        "clock" | "sky-clock" => run_clock(&args[2..]),
        "smol" | "playbook" => run_smol(&args[2..]),
        "foken" | "unify" => run_foken(&args[2..]),
        "osc" | "osc9000" => run_osc(&args[2..]),
        "serve" | "ultrawire" => run_serve(&args[2..]),
        "sleep" => run_sleep(&args[2..]),
        "m8a" => run_m8a(&args[2..]),
        "research" => run_research(&args[2..]),
        "bench" => {
            run_bench();
            Ok(())
        }
        "-h" | "--help" | "help" => {
            print_help();
            Ok(())
        }
        other => Err(format!("unknown subcommand '{other}' (try --help)")),
    };
    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("dyad: {e}");
            ExitCode::FAILURE
        }
    }
}
