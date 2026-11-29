#![deny(clippy::float_arithmetic)]

//! Standalone native Rust + ARM64 ASM + FASM `:9120` ULTRA-WIRE multiplexer binary.
//! Drop-in CLI parity replacement for the retired `ultrawire-go` daemon.

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use dyad_mapping::asm_aarch64::fold_b3_seal_asm;
use dyad_mapping::ultra_wire::{pack_beehive_envelope, LOVE_SEAL};
use dyad_mapping::ultrawire_audio::DEFAULT_FFMPEG_BIN;
use dyad_mapping::ultrawire_hub::{
    default_dogfood_path, default_repo_root, probe_snapshot_all, verify_wire_substrates,
    RunningServer, UltrawireConfig, UltrawireHub, ANDROID_TARGET_ABI,
};

fn parse_bool_str(v: &str) -> bool {
    !matches!(v.trim().to_ascii_lowercase().as_str(), "false" | "0" | "no" | "off")
}

fn next_arg_or_eq<'a>(args: &'a [String], idx: &mut usize) -> Option<(String, Option<&'a str>)> {
    let raw = args.get(*idx)?.as_str();
    let norm = raw.strip_prefix("--").or_else(|| raw.strip_prefix('-'))?;
    if let Some((k, v)) = norm.split_once('=') {
        return Some((k.to_string(), Some(v)));
    }
    Some((norm.to_string(), None))
}

fn take_val<'a>(
    args: &'a [String],
    idx: &mut usize,
    inline_val: Option<&'a str>,
    flag: &str,
) -> Result<&'a str, String> {
    if let Some(v) = inline_val {
        return Ok(v);
    }
    *idx += 1;
    args.get(*idx)
        .map(String::as_str)
        .ok_or_else(|| format!("flag --{flag} requires a value"))
}

fn run_ultrawire_cli(args: &[String]) -> Result<(), String> {
    let mut cfg = UltrawireConfig::default();
    let mut env_ear = true;
    let mut ffmpeg_bin = DEFAULT_FFMPEG_BIN.to_string();
    let mut mic_input = ":2".to_string();
    let mut probe_only = false;

    let mut i = 0usize;
    while i < args.len() {
        let Some((flag, inline_val)) = next_arg_or_eq(args, &mut i) else {
            return Err(format!("unexpected positional argument: {}", args[i]));
        };
        match flag.as_str() {
            "listen" => cfg.listen_addr = take_val(args, &mut i, inline_val, "listen")?.to_string(),
            "dogfood" => {
                cfg.dogfood_path = PathBuf::from(take_val(args, &mut i, inline_val, "dogfood")?)
            }
            "voice" => cfg.voice = take_val(args, &mut i, inline_val, "voice")?.to_string(),
            "repo-root" => {
                let p = take_val(args, &mut i, inline_val, "repo-root")?;
                cfg.repo_root = if p.is_empty() { None } else { Some(PathBuf::from(p)) };
            }
            "dyad-bin" => {
                // Accepted for drop-in CLI compatibility; all handlers run natively in-process.
                let _ = take_val(args, &mut i, inline_val, "dyad-bin")?;
            }
            "ollama" => cfg.ollama_url = take_val(args, &mut i, inline_val, "ollama")?.to_string(),
            "llm-model" => {
                cfg.llm_model = take_val(args, &mut i, inline_val, "llm-model")?.to_string()
            }
            "tts-model" => {
                cfg.tts_model = take_val(args, &mut i, inline_val, "tts-model")?.to_string()
            }
            "hu-tts-dir" => {
                cfg.hu_tts_dir = take_val(args, &mut i, inline_val, "hu-tts-dir")?.to_string()
            }
            "asr-url" => cfg.asr_url = take_val(args, &mut i, inline_val, "asr-url")?.to_string(),
            "cheet-url" => {
                cfg.cheet_url = take_val(args, &mut i, inline_val, "cheet-url")?.to_string()
            }
            "env-ear" => {
                env_ear = match inline_val {
                    Some(v) => parse_bool_str(v),
                    None => true,
                };
            }
            "ffmpeg-bin" => {
                ffmpeg_bin = take_val(args, &mut i, inline_val, "ffmpeg-bin")?.to_string()
            }
            "mic-input" => mic_input = take_val(args, &mut i, inline_val, "mic-input")?.to_string(),
            "probe" => probe_only = true,
            "h" | "help" => {
                println!(
                    "ultrawire {} — zero-float Rust + ARM64 ASM + FASM :9120 multiplexer ({LOVE_SEAL})\n\
                     FLAGS:\n\
                       --listen <addr>       (default 0.0.0.0:9120)\n\
                       --dogfood <path>      (default {})\n\
                       --voice <preset>      (am_michael|am_adam|bm_george|bm_lewis)\n\
                       --repo-root <dir>     (default {})\n\
                       --ollama <url>        (default http://127.0.0.1:11434)\n\
                       --llm-model <name>    (default gemma4:12b-nvfp4)\n\
                       --tts-model <name>    (default phonon:latest)\n\
                       --hu-tts-dir <dir>    (default /tmp/agy-tts)\n\
                       --asr-url <url>       (default http://127.0.0.1:9122)\n\
                       --env-ear[=bool]      (default true)\n\
                       --probe               Verify bare-metal ASM/FASM substrates, probe peers & exit",
                    env!("CARGO_PKG_VERSION"),
                    default_dogfood_path().display(),
                    default_repo_root()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| ".".to_string()),
                );
                return Ok(());
            }
            other => return Err(format!("unknown flag --{other}")),
        }
        i += 1;
    }

    let (arm_code, uw_wasm, osc_wasm) = verify_wire_substrates()?;

    if probe_only {
        let snap = probe_snapshot_all();
        let payload = format!(
            "target={ANDROID_TARGET_ABI}|voice={}|hermes_9119={}|hermes_pid={}|mp_56708={}|mp_mib={}|wa_8797={}|arm64_code={arm_code}|uw_wasm={uw_wasm}|osc_wasm={osc_wasm}",
            cfg.voice,
            snap.hermes.port_9119_open,
            snap.hermes.pid,
            snap.mempalace.port_56708_open,
            snap.mempalace.sqlite_mib,
            snap.wa_port_8797,
        );
        let env_str = pack_beehive_envelope("probe", &payload);
        let (_, b3_bytes) = fold_b3_seal_asm(payload.as_bytes());
        let b3 = String::from_utf8_lossy(&b3_bytes);
        println!(
            "ULTRA-WIRE Native Multiplexer (rust+arm64-asm+fasm · target={ANDROID_TARGET_ABI} · {LOVE_SEAL})"
        );
        println!(
            "  substrates  : arm64_bin_code={arm_code}B wire_wasm={uw_wasm}B osc9000_wasm={osc_wasm}B float_ops=0 b3={b3}"
        );
        println!(
            "  mempalace   : home={} port_56708={} sqlite_mib={} id={:?}",
            snap.mempalace.home_exists,
            snap.mempalace.port_56708_open,
            snap.mempalace.sqlite_mib,
            snap.mempalace.identity
        );
        println!(
            "  hermes      : home={} version={} pid={} sock={} port_9119={}",
            snap.hermes.home_exists,
            snap.hermes.code_version,
            snap.hermes.pid,
            snap.hermes.socket_exists,
            snap.hermes.port_9119_open
        );
        println!("  wa-stream   : port_8797={}", snap.wa_port_8797);
        println!("  envelope    : {env_str}");
        return Ok(());
    }

    let listen = cfg.listen_addr.clone();
    let voice = cfg.voice.clone();
    let llm = cfg.llm_model.clone();
    let tts = cfg.tts_model.clone();
    let hu_dir = cfg.hu_tts_dir.clone();
    let asr = cfg.asr_url.clone();
    let df = cfg.dogfood_path.display().to_string();

    let hub = UltrawireHub::new(cfg);
    let stop = Arc::new(AtomicBool::new(false));
    let _dream_w = hub.start_idle_dream_watcher(Arc::clone(&stop), 180);
    let _env_w = if env_ear {
        hub.start_environment_sentinel(Arc::clone(&stop), ffmpeg_bin, mic_input)
    } else {
        None
    };

    let srv = RunningServer::bind_and_spawn(hub, &listen)?;
    eprintln!(
        "ULTRA-WIRE Rust+ARM64+FASM listening on {listen} (addr={}, mode=GAIA-3, target={ANDROID_TARGET_ABI}, voice={voice}, llm={llm}, tts={tts}+piper@24kHz, hu_tts={hu_dir}, asr={asr}, arm64_code={arm_code}B, wire_wasm={uw_wasm}B, dogfood={df}, seal={LOVE_SEAL})",
        srv.addr
    );
    srv.wait();
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run_ultrawire_cli(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ultrawire: {e}");
            ExitCode::FAILURE
        }
    }
}
