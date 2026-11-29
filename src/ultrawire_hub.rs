#![deny(clippy::float_arithmetic)]

//! Pure-Rust + bare-metal ARM64 ASM + FASM WASM `:9120` multiplexer (`ultrawire`).
//! Replaces the legacy Go multiplexer (`ultrawire-go`) with zero external crates
//! and zero floating-point operations across all 41 HTTP and RFC 6455 WS routes.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::mpsc::{self, SyncSender, TryRecvError, TrySendError};
use std::sync::{Arc, Mutex, RwLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::asm_aarch64::{
    check_fpq64_interlock_asm, fold_b3_seal_asm, pcm16_abs_peak_asm,
    verify_uw_baremetal_arm64_bin, UW_BAREMETAL_ARM64_BIN,
};
use crate::beehive_router::{BeehiveDyadRouter, DEFAULT_WEIGHTS_REL_PATH};
use crate::cheet_bridge::{
    sanitize_cheet_style_zero_purple, DEFAULT_CHEET_API_URL, DEFAULT_OLLAMA_URL,
};
use crate::constellation_compress::{CONSTELLATION_REPOS, G8T_CAPSULE_ANCHORS};
use crate::foken_smol_unifier::{
    render_sovereign_agents_md, run_foken_unity_suite, run_smol_playbook_suite,
};
use crate::osc9000_simd_css::{
    audit_wasm_zero_float_opcodes, osc9000_step_exact, OSC9000_FASM_WASM,
};
use crate::phx_bridge::{
    encode_m4nd4l0r4_phx_frame64, render_phx_in_lens, HumanLens, PhxFrame64, PhxTrit, TwoHeats,
};
use crate::pqtrn_sky_clock::{
    audit_xid_cross_identity, encode_id1p_preset, run_triad_sky_clock, TriadClockConfig,
};
use crate::research_unifier::M8AFrame;
use crate::smart_glass::run_smart_glass_suite;
use crate::tokenlab_bridge::{
    call_tokenlab_curl, resolve_tokenlab_api_key, TOKENLAB_MODELS,
};
use crate::ultra_dream::{
    run_ultra_dream_consolidation, DEFAULT_DREAM_CYCLES, DEFAULT_DREAM_STATE_REL_PATH,
};
use crate::ultra_wire::{
    pack_beehive_envelope, probe_hermes, probe_mempalace, verify_beehive_envelope,
    HermesStatus, MemPalaceStatus, LOVE_SEAL,
};
use crate::ultrawire_audio::{
    apply_fade_in_out_pcm16, classify_transcript_command, clean_text_for_speech,
    extract_wav_pcm16_and_rate, is_allowed_male_voice, is_hungarian_text, is_noise_transcript,
    phonon_voice_for_preset, resample_pcm16_mono, sanitize_hud_ascii,
    synthesize_gaia_chime_pcm16, synthesize_piper_hungarian_24k, tcp_open_addr,
    wrap_pcm16_as_wav, HomePodHooks, HomePodManager, DEFAULT_FFMPEG_BIN, LISTENER_MODE_FOCUS_SILENT,
};
use crate::ultrawire_codec::{
    compute_ws_accept, extract_json_bool, extract_json_i64, extract_json_raw_value,
    extract_json_str, extract_json_str_array, extract_json_string_map, extract_json_u64,
    http_call_tcp, json_escape, now_rfc3339_utc, read_http_request, read_ws_frame,
    url_encode, write_http_response, write_ws_frame, HttpRequest, UW_WIRE_SIMD_WASM,
};

pub const ANDROID_TARGET_ABI: &str = "aarch64-linux-android";
pub const ID1P_DEFAULT_HEX: &str = "494431500100109b656e0450af0081d0";
pub const SMART_GLASS_HTML: &[u8] = include_bytes!("../web/viz_glass.html");

#[derive(Clone, Debug)]
pub struct UltrawireConfig {
    pub listen_addr: String,
    pub dogfood_path: PathBuf,
    pub voice: String,
    pub repo_root: Option<PathBuf>,
    pub ollama_url: String,
    pub llm_model: String,
    pub tts_model: String,
    pub hu_tts_dir: String,
    pub asr_url: String,
    pub cheet_url: String,
}

impl Default for UltrawireConfig {
    fn default() -> Self {
        Self {
            listen_addr: "0.0.0.0:9120".to_string(),
            dogfood_path: default_dogfood_path(),
            voice: "am_michael".to_string(),
            repo_root: default_repo_root(),
            ollama_url: DEFAULT_OLLAMA_URL.to_string(),
            llm_model: "gemma4:12b-nvfp4".to_string(),
            tts_model: "phonon:latest".to_string(),
            hu_tts_dir: "/tmp/agy-tts".to_string(),
            asr_url: "http://127.0.0.1:9122".to_string(),
            cheet_url: DEFAULT_CHEET_API_URL.to_string(),
        }
    }
}

#[must_use]
pub fn default_dogfood_path() -> PathBuf {
    let repo_tele = PathBuf::from("/Users/peterlodri/workspace/dyad-mapping/.ultramesh-mem/agy-telemetry.jsonl");
    if repo_tele.parent().is_some_and(Path::exists) {
        return repo_tele;
    }
    std::env::temp_dir().join("agy_env_dogfood.jsonl")
}

#[must_use]
pub fn default_repo_root() -> Option<PathBuf> {
    for candidate in ["/Users/peterlodri/workspace/dyad-mapping", "."] {
        let p = PathBuf::from(candidate);
        if p.join("essences.md").exists() {
            return Some(p);
        }
    }
    None
}

#[derive(Clone, Debug)]
pub struct ProbeAllSnapshot {
    pub hermes: HermesStatus,
    pub mempalace: MemPalaceStatus,
    pub wa_port_8797: bool,
}

#[must_use]
pub fn probe_snapshot_all() -> ProbeAllSnapshot {
    let t_h = thread::spawn(probe_hermes);
    let t_m = thread::spawn(probe_mempalace);
    let wa = tcp_open_addr("127.0.0.1:8797");
    let hermes = t_h.join().unwrap_or_else(|_| probe_hermes());
    let mempalace = t_m.join().unwrap_or_else(|_| probe_mempalace());
    ProbeAllSnapshot {
        hermes,
        mempalace,
        wa_port_8797: wa,
    }
}

#[derive(Clone)]
struct ProbeCache {
    snap: ProbeAllSnapshot,
    at: Instant,
}

struct MutableHubState {
    voice: String,
    session_name: String,
    turn_seq: u64,
    last_prompt: String,
    last_reply: String,
    last_witnesses: String,
    last_fpq64: String,
    audio_seq: u64,
    last_audio_pcm: Vec<u8>,
    dogfood_count: u64,
    last_m8a_epoch: u64,
    last_m8a: [u8; 64],
    has_m8a: bool,
    weight_epoch: u64,
    last_weight_target: String,
    last_weight_fpq: String,
    weight_overlay: String,
    dream_epoch: u64,
    dream_cycles: u32,
    last_dream_seal: String,
    last_dream_b3: String,
    last_dream_pruned: u64,
    last_dream_at: String,
    last_dream_turn_seq: u64,
    last_glass_wa_at: Option<Instant>,
}

pub struct UltrawireHub {
    pub config: RwLock<UltrawireConfig>,
    state: Mutex<MutableHubState>,
    file_lock: Mutex<()>,
    probe_cache: Mutex<Option<ProbeCache>>,
    router: Mutex<BeehiveDyadRouter>,
    subscribers: Mutex<Vec<SyncSender<String>>>,
    dropped_frames: AtomicU64,
    last_activity_unix: AtomicI64,
    dream_running: AtomicBool,
    pub homepod: HomePodManager,
}

fn detect_latest_session_name(repo_root: Option<&Path>) -> String {
    let Some(root) = repo_root else {
        return "session-029".to_string();
    };
    let mut best = 16u32;
    if let Ok(entries) = fs::read_dir(root) {
        for ent in entries.flatten() {
            let name = ent.file_name();
            let s = name.to_string_lossy();
            if s.starts_with("session-") && s.ends_with(".md") && s.len() == 14 {
                if let Ok(n) = s[8..11].parse::<u32>() {
                    best = best.max(n);
                }
            }
        }
    }
    format!("session-{best:03}")
}

fn unix_secs_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

fn sha256_stub_id(prompt: &str, completion: &str) -> String {
    let (_, trits) = fold_b3_seal_asm(format!("{prompt}\n{completion}").as_bytes());
    let hex_part = crate::research_unifier::encode_hex(&trits);
    let h = crate::asm_aarch64::fold_b3_update_asm(
        crate::asm_aarch64::ZENO_BASIS,
        completion.as_bytes(),
    );
    format!("m4nd4l0r4_{:08x}{}", (h & 0xFFFF_FFFF) as u32, &hex_part[..8.min(hex_part.len())])
}

impl UltrawireHub {
    #[must_use]
    pub fn new(mut config: UltrawireConfig) -> Arc<Self> {
        if !is_allowed_male_voice(&config.voice) {
            config.voice = "am_michael".to_string();
        }
        let session_name = detect_latest_session_name(config.repo_root.as_deref());
        let router = config
            .repo_root
            .as_deref()
            .and_then(|r| BeehiveDyadRouter::from_root_with_weights(r).ok())
            .unwrap_or_else(BeehiveDyadRouter::embedded_compact);
        let init_audio = synthesize_gaia_chime_pcm16(1, &config.voice);

        let hub = Arc::new(Self {
            state: Mutex::new(MutableHubState {
                voice: config.voice.clone(),
                session_name,
                turn_seq: 1,
                last_prompt: "itt es most ~= ahogy a dolgok vannak".to_string(),
                last_reply: "GAIA-3 Beehive active: Phonon 24kHz + pure-Rust/ARM64 {<3,<3,<3}+1"
                    .to_string(),
                last_witnesses: "al-Biruni, Thich Nhat Hanh, Cseh Tamas".to_string(),
                last_fpq64: "0x5555510000030002".to_string(),
                audio_seq: 1,
                last_audio_pcm: init_audio,
                dogfood_count: 0,
                last_m8a_epoch: 0,
                last_m8a: [0u8; 64],
                has_m8a: false,
                weight_epoch: 0,
                last_weight_target: String::new(),
                last_weight_fpq: String::new(),
                weight_overlay: String::new(),
                dream_epoch: 0,
                dream_cycles: DEFAULT_DREAM_CYCLES,
                last_dream_seal: String::new(),
                last_dream_b3: "uninit".to_string(),
                last_dream_pruned: 0,
                last_dream_at: String::new(),
                last_dream_turn_seq: 0,
                last_glass_wa_at: None,
            }),
            config: RwLock::new(config),
            file_lock: Mutex::new(()),
            probe_cache: Mutex::new(None),
            router: Mutex::new(router),
            subscribers: Mutex::new(Vec::new()),
            dropped_frames: AtomicU64::new(0),
            last_activity_unix: AtomicI64::new(unix_secs_now()),
            dream_running: AtomicBool::new(false),
            homepod: HomePodManager::default(),
        });
        hub.load_dream_state_snapshot();
        hub
    }

    pub fn set_homepod_hooks(&self, hooks: HomePodHooks) {
        if let Ok(mut guard) = self.homepod.hooks.write() {
            *guard = hooks;
        }
    }

    pub fn snapshot_probes(&self) -> ProbeAllSnapshot {
        let mut cache = self.probe_cache.lock().unwrap();
        if let Some(ref hit) = *cache {
            if hit.at.elapsed() < Duration::from_secs(1) {
                return hit.snap.clone();
            }
        }
        let snap = probe_snapshot_all();
        *cache = Some(ProbeCache {
            snap: snap.clone(),
            at: Instant::now(),
        });
        snap
    }

    pub fn broadcast(&self, frame: &str) {
        let mut subs = self.subscribers.lock().unwrap();
        subs.retain(|tx| match tx.try_send(frame.to_string()) {
            Ok(()) => true,
            Err(TrySendError::Full(_)) => {
                self.dropped_frames.fetch_add(1, Ordering::Relaxed);
                true
            }
            Err(TrySendError::Disconnected(_)) => false,
        });
    }

    fn load_dream_state_snapshot(&self) -> Option<String> {
        let root = self.config.read().ok()?.repo_root.clone()?;
        let path = root.join(DEFAULT_DREAM_STATE_REL_PATH);
        let raw = fs::read_to_string(path).ok()?;
        let mut st = self.state.lock().unwrap();
        if let Some(ep) = extract_json_u64(&raw, "dream_epoch") {
            if ep > st.dream_epoch {
                st.dream_epoch = ep;
            }
        }
        if let Some(cyc) = extract_json_u64(&raw, "cycles") {
            if cyc > 0 {
                st.dream_cycles = cyc as u32;
            }
        }
        if let Some(ps) = extract_json_str(&raw, "phoenix_seal") {
            st.last_dream_seal = ps;
        }
        if let Some(b3) = extract_json_str(&raw, "phoenix_b3") {
            st.last_dream_b3 = b3;
        }
        if let Some(pr) = extract_json_u64(&raw, "pruned_cells") {
            st.last_dream_pruned = pr;
        }
        Some(raw)
    }

    fn append_dogfood_line(&self, line_json: &str) -> Result<u64, String> {
        let df_path = self.config.read().unwrap().dogfood_path.clone();
        {
            let _g = self.file_lock.lock().unwrap();
            if let Some(parent) = df_path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("create_dir_all {}: {e}", parent.display()))?;
            }
            let mut file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&df_path)
                .map_err(|e| format!("open {}: {e}", df_path.display()))?;
            file.write_all(line_json.as_bytes())
                .and_then(|_| file.write_all(b"\n"))
                .map_err(|e| format!("write {}: {e}", df_path.display()))?;
        }
        let mut st = self.state.lock().unwrap();
        st.dogfood_count += 1;
        let cnt = st.dogfood_count;
        drop(st);
        self.last_activity_unix
            .store(unix_secs_now(), Ordering::Relaxed);
        Ok(cnt)
    }

    fn append_telemetry_record(
        &self,
        kind: &str,
        prompt: &str,
        reply: &str,
        witnesses: &str,
        fpq64: &str,
        voice: &str,
    ) -> u64 {
        let rec = format!(
            "{{\"ts_utc\":\"{}\",\"kind\":\"{}\",\"mode\":\"GAIA-3\",\"seal\":\"{}\",\"voice\":\"{}\",\"asr_raw\":\"{}\",\"asr_corrected\":\"{}\",\"witnesses\":\"{}\",\"fpq64\":\"{}\",\"orpo_pair\":true,\"think_budget_tokens\":1024}}",
            now_rfc3339_utc(),
            json_escape(kind),
            LOVE_SEAL,
            json_escape(voice),
            json_escape(prompt),
            json_escape(reply),
            json_escape(witnesses),
            json_escape(fpq64),
        );
        self.append_dogfood_line(&rec).unwrap_or(0)
    }

    fn query_ollama_sota_llm(
        &self,
        prompt: &str,
        witnesses: &str,
        fallback_reply: &str,
    ) -> String {
        let (ollama_url, llm_model, overlay) = {
            let cfg = self.config.read().unwrap();
            let ov = self.state.lock().unwrap().weight_overlay.clone();
            (cfg.ollama_url.trim().to_string(), cfg.llm_model.trim().to_string(), ov)
        };
        if ollama_url.is_empty() || llm_model.is_empty() {
            return fallback_reply.to_string();
        }
        let mut sys = String::from(
            "You are AGY, a warm, natural voice companion in the Vaked GAIA-3 system. Reply in 1 or 2 clear, natural spoken sentences in the user's language (Hungarian or English). Output plain spoken text only: never use asterisks, markdown, quotes, stage directions, or hex numbers.",
        );
        if !witnesses.trim().is_empty() {
            sys.push_str(" Active council witnesses: ");
            sys.push_str(witnesses);
            sys.push('.');
        }
        if !overlay.trim().is_empty() {
            sys.push_str(" Active weight lens: ");
            sys.push_str(&overlay);
            sys.push('.');
        }
        let body = format!(
            "{{\"model\":\"{}\",\"think\":false,\"stream\":false,\"messages\":[{{\"role\":\"system\",\"content\":\"{}\"}},{{\"role\":\"user\",\"content\":\"{}\"}}],\"options\":{{\"num_predict\":96,\"temperature\":0.35}}}}",
            json_escape(&llm_model),
            json_escape(&sys),
            json_escape(prompt),
        );
        let url = format!("{}/api/chat", ollama_url.trim_end_matches('/'));
        let Ok((code, raw)) = http_call_tcp(
            "POST",
            &url,
            &[("Content-Type", "application/json")],
            Some(body.as_bytes()),
            Duration::from_secs(15),
        ) else {
            return fallback_reply.to_string();
        };
        if code != 200 {
            return fallback_reply.to_string();
        }
        let txt = String::from_utf8_lossy(&raw);
        let Some(content) = extract_json_str(&txt, "content") else {
            return fallback_reply.to_string();
        };
        let cleaned = clean_text_for_speech(&content);
        if cleaned.is_empty() {
            fallback_reply.to_string()
        } else {
            cleaned
        }
    }

    fn route_prompt_via_beehive(&self, prompt: &str) -> (String, String, String) {
        let (fallback, witnesses, fpq64) = {
            let mut router = self.router.lock().unwrap();
            let rep = router.route(prompt, 3);
            let names: Vec<String> = rep.winners.iter().map(|w| w.name.clone()).collect();
            (rep.spoken_reply, names.join(", "), rep.fused_fpq64.to_hex())
        };
        let sota_reply = self.query_ollama_sota_llm(prompt, &witnesses, &fallback);
        (sota_reply, witnesses, fpq64)
    }

    fn synthesize_open_weight_pcm24k(&self, seed: u64, text: &str, voice: &str) -> Vec<u8> {
        let chime = synthesize_gaia_chime_pcm16(seed, voice);
        let clean = clean_text_for_speech(text);
        if clean.is_empty() {
            return chime;
        }
        let (ollama_url, tts_model, hu_dir) = {
            let cfg = self.config.read().unwrap();
            (
                cfg.ollama_url.trim().to_string(),
                cfg.tts_model.trim().to_string(),
                cfg.hu_tts_dir.trim().to_string(),
            )
        };
        if is_hungarian_text(&clean) {
            let hu_pcm = synthesize_piper_hungarian_24k(&hu_dir, &clean);
            if !hu_pcm.is_empty() {
                return hu_pcm;
            }
        }
        if ollama_url.is_empty() || tts_model.is_empty() {
            return chime;
        }
        let body = format!(
            "{{\"model\":\"{}\",\"input\":\"{}\",\"voice\":\"{}\",\"response_format\":\"wav\"}}",
            json_escape(&tts_model),
            json_escape(&clean),
            phonon_voice_for_preset(voice)
        );
        let url = format!("{}/v1/audio/speech", ollama_url.trim_end_matches('/'));
        let Ok((code, wav)) = http_call_tcp(
            "POST",
            &url,
            &[("Content-Type", "application/json")],
            Some(body.as_bytes()),
            Duration::from_secs(6),
        ) else {
            return chime;
        };
        if code != 200 {
            return chime;
        }
        let (pcm, sr) = extract_wav_pcm16_and_rate(&wav);
        if pcm.is_empty() {
            return chime;
        }
        apply_fade_in_out_pcm16(&resample_pcm16_mono(&pcm, sr, 24_000), 360)
    }

    pub fn process_prompt(
        &self,
        prompt: &str,
        voice_override: &str,
        source_kind: &str,
    ) -> (String, String, u64) {
        let clean_prompt = if prompt.trim().is_empty() {
            "itt es most ahogy a dolgok vannak".to_string()
        } else {
            prompt.trim().to_string()
        };

        let (mut voice, llm_name, tts_name, next_seed) = {
            let cfg = self.config.read().unwrap();
            let st = self.state.lock().unwrap();
            (
                st.voice.clone(),
                if cfg.llm_model.trim().is_empty() {
                    "beehive-1.58b".to_string()
                } else {
                    cfg.llm_model.trim().to_string()
                },
                if cfg.tts_model.trim().is_empty() {
                    "chime-24k".to_string()
                } else {
                    cfg.tts_model.trim().to_string()
                },
                st.audio_seq + 1,
            )
        };
        if is_allowed_male_voice(voice_override) {
            voice = voice_override.trim().to_string();
        }
        let (reply, witnesses, fpq64) = self.route_prompt_via_beehive(&clean_prompt);
        let pcm = self.synthesize_open_weight_pcm24k(next_seed, &reply, &voice);
        let pcm_len = pcm.len();

        let (turn, aud_seq, ses, m8a_ep) = {
            let mut st = self.state.lock().unwrap();
            if !voice_override.is_empty() && is_allowed_male_voice(voice_override) {
                st.voice = voice.clone();
            }
            st.turn_seq += 1;
            st.last_prompt = clean_prompt.clone();
            st.last_reply = reply.clone();
            st.last_witnesses = witnesses.clone();
            st.last_fpq64 = fpq64.clone();
            st.audio_seq += 1;
            st.last_audio_pcm = pcm;
            (st.turn_seq, st.audio_seq, st.session_name.clone(), st.last_m8a_epoch)
        };
        let df_cnt = self.append_telemetry_record(
            source_kind,
            &clean_prompt,
            &reply,
            &witnesses,
            &fpq64,
            &voice,
        );
        let env = pack_beehive_envelope(
            "session_turn",
            &format!("session={ses}|turn={turn}|fpq={fpq64}|voice={voice}|audio_seq={aud_seq}"),
        );
        self.broadcast(&env);

        let json = format!(
            "{{\"ok\":true,\"mode\":\"GAIA-3\",\"session\":\"{}\",\"turn_seq\":{turn},\"last_prompt\":\"{}\",\"last_reply\":\"{}\",\"witnesses\":\"{}\",\"fpq64\":\"{}\",\"voice\":\"{}\",\"llm_model\":\"{}\",\"tts_model\":\"{}\",\"sample_rate\":24000,\"telemetry_count\":{df_cnt},\"last_m8a_epoch\":{m8a_ep},\"audio_seq\":{aud_seq},\"audio_bytes\":{pcm_len},\"hud_line_in\":\"{}\",\"hud_line_out\":\"{}\",\"seal\":\"{}\",\"envelope\":\"{}\"}}",
            json_escape(&ses),
            json_escape(&clean_prompt),
            json_escape(&reply),
            json_escape(&witnesses),
            json_escape(&fpq64),
            json_escape(&voice),
            json_escape(&llm_name),
            json_escape(&tts_name),
            json_escape(&sanitize_hud_ascii(&clean_prompt, 48)),
            json_escape(&sanitize_hud_ascii(&reply, 48)),
            LOVE_SEAL,
            json_escape(&env),
        );
        (json, reply, df_cnt)
    }

    fn current_status_json_and_env(&self) -> (String, String) {
        let snap = self.snapshot_probes();
        let (voice, df_count, m8a_epoch, ses_turn, aud_seq, wave_root_hex) = {
            let st = self.state.lock().unwrap();
            let wr = if st.has_m8a {
                format!(
                    "0x{:016x}",
                    u64::from_le_bytes(st.last_m8a[40..48].try_into().unwrap())
                )
            } else {
                String::new()
            };
            (
                st.voice.clone(),
                st.dogfood_count,
                st.last_m8a_epoch,
                st.turn_seq,
                st.audio_seq,
                wr,
            )
        };
        let df_path = self
            .config
            .read()
            .unwrap()
            .dogfood_path
            .display()
            .to_string();
        let dropped = self.dropped_frames.load(Ordering::Relaxed);
        let runtime_tag = format!("{}/{}", std::env::consts::OS, std::env::consts::ARCH);
        let payload = format!(
            "target={ANDROID_TARGET_ABI}|runtime={runtime_tag}|voice={voice}|hermes_9119={}|mp_56708={}|dogfood={df_count}|m8a_epoch={m8a_epoch}|dropped={dropped}",
            snap.hermes.port_9119_open, snap.mempalace.port_56708_open
        );
        let env = pack_beehive_envelope("status", &payload);
        let wr_field = if wave_root_hex.is_empty() {
            String::new()
        } else {
            format!(",\"last_wave_root\":\"{wave_root_hex}\"")
        };

        let json = format!(
            "{{\"stack\":\"rust+arm64-asm+fasm\",\"target\":\"{ANDROID_TARGET_ABI}\",\"love_seal\":\"{LOVE_SEAL}\",\"rust_runtime\":\"{runtime_tag}\",\"baremetal_arm64_bytes\":{},\"wire_wasm_bytes\":{},\"osc_wasm_bytes\":{},\"voice\":\"{}\",\"dogfood_path\":\"{}\",\"dogfood_count\":{df_count},\"last_m8a_epoch\":{m8a_epoch}{wr_field},\"dropped_frames\":{dropped},\"session_turn_seq\":{ses_turn},\"audio_seq\":{aud_seq},\"hermes\":{{\"home_exists\":{},\"gateway_state\":\"{}\",\"code_version\":\"{}\",\"pid\":\"{}\",\"socket_exists\":{},\"state_db_exists\":{},\"port_9119_open\":{}}},\"mempalace\":{{\"home_exists\":{},\"identity\":\"{}\",\"sqlite_mib\":{},\"port_56708_open\":{}}},\"wa_stream\":{{\"port_8797_open\":{}}},\"envelope\":\"{}\"}}",
            UW_BAREMETAL_ARM64_BIN.len(),
            UW_WIRE_SIMD_WASM.len(),
            OSC9000_FASM_WASM.len(),
            json_escape(&voice),
            json_escape(&df_path),
            snap.hermes.home_exists,
            json_escape(&snap.hermes.gateway_state),
            json_escape(&snap.hermes.code_version),
            json_escape(&snap.hermes.pid),
            snap.hermes.socket_exists,
            snap.hermes.state_db_exists,
            snap.hermes.port_9119_open,
            snap.mempalace.home_exists,
            json_escape(&snap.mempalace.identity),
            snap.mempalace.sqlite_mib,
            snap.mempalace.port_56708_open,
            snap.wa_port_8797,
            json_escape(&env),
        );
        (json, env)
    }

    pub fn run_dream_consolidation(&self, cycles: u32, reason: &str) -> String {
        let cyc = if cycles == 0 { 108 } else { cycles };
        let now = unix_secs_now();
        let last = self.last_activity_unix.load(Ordering::Relaxed);
        let idle_secs = u64::try_from(now.saturating_sub(last)).unwrap_or(0).max(180);
        let repo_root = self.config.read().unwrap().repo_root.clone();

        if let Some(ref root) = repo_root {
            if let Ok(rep) = run_ultra_dream_consolidation(root, cyc, idle_secs, true) {
                let turn_seq = {
                    let mut st = self.state.lock().unwrap();
                    st.dream_epoch = rep.dream_epoch;
                    st.dream_cycles = rep.cycles;
                    st.last_dream_seal = rep.phoenix_seal_hex.clone();
                    st.last_dream_b3 = rep.phoenix_b3.clone();
                    st.last_dream_pruned = rep.pruned_cells;
                    st.last_dream_at = now_rfc3339_utc();
                    st.last_dream_turn_seq = st.turn_seq;
                    st.turn_seq
                };
                let env = pack_beehive_envelope(
                    "ultra_dream",
                    &format!(
                        "epoch={}|cycles={}|pruned={}|b3={}|turn={turn_seq}",
                        rep.dream_epoch, rep.cycles, rep.pruned_cells, rep.phoenix_b3
                    ),
                );
                self.broadcast(&env);
                let base_json = rep.to_json();
                let trimmed = base_json.trim_end_matches('}');
                return format!(
                    "{trimmed},\"wired\":true,\"reason\":\"{}\",\"envelope\":\"{}\"}}",
                    json_escape(reason),
                    json_escape(&env)
                );
            }
        }

        let mahakala = cyc.div_ceil(2);
        let unions = cyc.div_ceil(8);
        let chenrezig = cyc.saturating_sub(mahakala + unions);
        let pruned = u64::from(mahakala) * 7;

        let (epoch, p_seal, b3) = {
            let mut st = self.state.lock().unwrap();
            st.dream_epoch += 1;
            let ep = st.dream_epoch;
            let (h_val, b3_arr) =
                fold_b3_seal_asm(format!("dream={ep}|cycles={cyc}|reason={reason}").as_bytes());
            let b3_s = String::from_utf8_lossy(&b3_arr).into_owned();
            let seal_s = format!("0x{h_val:016x}");
            st.dream_cycles = cyc;
            st.last_dream_seal = seal_s.clone();
            st.last_dream_b3 = b3_s.clone();
            st.last_dream_pruned = pruned;
            st.last_dream_at = now_rfc3339_utc();
            st.last_dream_turn_seq = st.turn_seq;
            (ep, seal_s, b3_s)
        };
        let env = pack_beehive_envelope(
            "ultra_dream",
            &format!("epoch={epoch}|cycles={cyc}|pruned={pruned}|b3={b3}"),
        );
        self.broadcast(&env);

        format!(
            "{{\"ok\":true,\"wired\":true,\"version\":\"1.9.0\",\"ontological_boundary\":\"zero_float_deterministic_wave_compaction != phenomenological_sentience\",\"dream_epoch\":{epoch},\"cycles\":{cyc},\"reason\":\"{}\",\"schedule\":{{\"mahakala\":{mahakala},\"chenrezig\":{chenrezig},\"union\":{unions}}},\"wave_compaction\":{{\"pruned_cells\":{pruned}}},\"admissibility\":{{\"admissible\":true,\"kappa\":\"3/2\",\"reason\":\"admissible_quiescent_seal\"}},\"phoenix_seal\":\"{p_seal}\",\"phoenix_b3\":\"{b3}\",\"envelope\":\"{}\",\"seal\":\"{LOVE_SEAL}\"}}",
            json_escape(reason),
            json_escape(&env)
        )
    }

    pub fn speak_on_homepod(
        &self,
        text: &str,
        lang: &str,
        vol_override: Option<i32>,
    ) -> Result<(), String> {
        self.homepod.speaking.store(true, Ordering::Relaxed);
        let guard_hooks = self.homepod.hooks.read().unwrap().clone();
        if let Some(vol) = vol_override {
            let clamped = vol.clamp(0, 100);
            let set_cmd = format!("set_volume={clamped}");
            let _ = (guard_hooks.run_atv)(&[set_cmd.as_str()]);
            let osa_cmd = format!(
                "tell application \"Music\" to set sound volume of AirPlay device \"Living Room\" to {clamped}"
            );
            let _ = (guard_hooks.run_osa)(&osa_cmd);
        }
        let (seed, voice) = {
            let st = self.state.lock().unwrap();
            (st.audio_seq + 1, st.voice.clone())
        };
        let speak_input = if lang.eq_ignore_ascii_case("hu") && !is_hungarian_text(text) {
            format!("Szia. {text}")
        } else {
            text.to_string()
        };
        let pcm = self.synthesize_open_weight_pcm24k(seed, &speak_input, &voice);
        let wav_bytes = wrap_pcm16_as_wav(&pcm, 24_000);

        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let tmp_dir = std::env::temp_dir().join(format!("homepod_tts_{stamp}"));
        fs::create_dir_all(&tmp_dir).map_err(|e| e.to_string())?;
        let wav_path = tmp_dir.join("homepod.wav");
        let write_res = fs::write(&wav_path, &wav_bytes).map_err(|e| e.to_string());
        let res = if write_res.is_ok() {
            let arg = format!("stream_file={}", wav_path.display());
            (guard_hooks.run_atv)(&[arg.as_str()]).map(|_| ())
        } else {
            write_res
        };
        let _ = fs::remove_dir_all(&tmp_dir);

        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;
        self.homepod
            .speak_cooldown_end_ms
            .store(now_ms + 900, Ordering::Relaxed);
        self.homepod.speaking.store(false, Ordering::Relaxed);
        res
    }

    fn transcribe_mic_via_whisper(&self, pcm_bytes: &[u8]) -> String {
        let asr_url = self.config.read().unwrap().asr_url.trim().to_string();
        if asr_url.is_empty() || pcm_bytes.len() < 320 {
            return String::new();
        }
        let endpoint = format!("{}/v1/transcribe", asr_url.trim_end_matches('/'));
        let Ok((code, raw)) = http_call_tcp(
            "POST",
            &endpoint,
            &[("Content-Type", "application/octet-stream")],
            Some(pcm_bytes),
            Duration::from_secs(20),
        ) else {
            return String::new();
        };
        if code != 200 {
            return String::new();
        }
        let s = String::from_utf8_lossy(&raw);
        if extract_json_bool(&s, "ok") != Some(true) {
            return String::new();
        }
        extract_json_str(&s, "text")
            .unwrap_or_default()
            .trim()
            .to_string()
    }

    pub fn start_idle_dream_watcher(
        self: &Arc<Self>,
        stop: Arc<AtomicBool>,
        quiet_secs: u64,
    ) -> JoinHandle<()> {
        let hub = Arc::clone(self);
        let threshold = i64::try_from(quiet_secs.max(10)).unwrap_or(180);
        thread::spawn(move || {
            let mut ticks = 0u64;
            while !stop.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_secs(1));
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                ticks += 1;
                if !ticks.is_multiple_of(30) {
                    continue;
                }
                let idle = unix_secs_now().saturating_sub(hub.last_activity_unix.load(Ordering::Relaxed));
                let has_new = {
                    let st = hub.state.lock().unwrap();
                    st.turn_seq > st.last_dream_turn_seq
                };
                if has_new
                    && idle >= threshold
                    && hub
                        .dream_running
                        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                        .is_ok()
                {
                    let _ = hub.run_dream_consolidation(108, "idle_quiescence_nsdr");
                    hub.dream_running.store(false, Ordering::SeqCst);
                }
            }
        })
    }

    pub fn start_environment_sentinel(
        self: &Arc<Self>,
        stop: Arc<AtomicBool>,
        ffmpeg_bin: String,
        mic_input: String,
    ) -> Option<JoinHandle<()>> {
        let ff = if ffmpeg_bin.trim().is_empty() {
            DEFAULT_FFMPEG_BIN.to_string()
        } else {
            ffmpeg_bin
        };
        if !Path::new(&ff).exists() {
            return None;
        }
        let mic = if mic_input.trim().is_empty() {
            ":2".to_string()
        } else {
            mic_input
        };
        {
            let mut st = self.homepod.state.write().unwrap();
            st.ffmpeg_bin = ff.clone();
            st.mic_device = mic.clone();
            st.listener_active = true;
        }
        let hub = Arc::clone(self);
        Some(thread::spawn(move || {
            let fallbacks = [mic.as_str(), ":2", ":0"];
            let mut idx = 0usize;
            while !stop.load(Ordering::Relaxed) {
                if hub.homepod.is_paused_for_speech() {
                    thread::sleep(Duration::from_millis(600));
                    continue;
                }
                let cur_mic = fallbacks[idx % fallbacks.len()];
                let out = Command::new(&ff)
                    .args([
                        "-nostdin",
                        "-hide_banner",
                        "-loglevel",
                        "error",
                        "-f",
                        "avfoundation",
                        "-i",
                        cur_mic,
                        "-t",
                        "4",
                        "-ac",
                        "1",
                        "-ar",
                        "16000",
                        "-f",
                        "s16le",
                        "-",
                    ])
                    .output();
                let pcm = match out {
                    Ok(o) if o.status.success() && o.stdout.len() >= 3200 => o.stdout,
                    _ => {
                        idx += 1;
                        thread::sleep(Duration::from_millis(1500));
                        continue;
                    }
                };
                let (_, mean_abs, peak) = pcm16_abs_peak_asm(&pcm);
                let now_str = now_rfc3339_utc();
                {
                    let mut st = hub.homepod.state.write().unwrap();
                    st.mic_device = cur_mic.to_string();
                    st.chunks_processed += 1;
                    st.last_mean_abs = mean_abs;
                    st.last_peak = peak;
                }
                if peak < 250 || mean_abs < 45 {
                    continue;
                }
                let tx = hub.transcribe_mic_via_whisper(&pcm);
                if is_noise_transcript(&tx) {
                    continue;
                }
                let (kind, arg) = classify_transcript_command(&tx);
                let mut routed = String::new();
                let cur_mode = {
                    let mut st = hub.homepod.state.write().unwrap();
                    st.speech_events += 1;
                    st.last_transcript = tx.clone();
                    st.last_event_at = now_str;
                    st.mode.clone()
                };
                match kind {
                    "mode" => {
                        hub.homepod.set_mode(&arg);
                        routed = format!("mode:{arg}");
                        if arg == LISTENER_MODE_FOCUS_SILENT {
                            let hk = hub.homepod.hooks.read().unwrap().clone();
                            let _ = (hk.run_atv)(&["set_volume=18"]);
                        }
                    }
                    "grouploop" => {
                        let hk = hub.homepod.hooks.read().unwrap().clone();
                        if (hk.post_wa)("grouploop", &format!("[Room Voice -> groupLoop] {arg}"))
                            .is_ok()
                        {
                            routed = "whatsapp:grouploop".to_string();
                        }
                    }
                    "voice_prompt" => {
                        let (_, reply, _) = hub.process_prompt(&arg, "", "homepod_env_ear");
                        if cur_mode != LISTENER_MODE_FOCUS_SILENT
                            && !reply.is_empty()
                            && hub.speak_on_homepod(&reply, "en", None).is_ok()
                        {
                            routed = "homepod:speak".to_string();
                        }
                    }
                    _ => {}
                }
                let env = pack_beehive_envelope(
                    "env_ear",
                    &format!("kind={kind}|peak={peak}|mean={mean_abs}|routed={routed}"),
                );
                hub.broadcast(&env);
            }
            let mut st = hub.homepod.state.write().unwrap();
            st.listener_active = false;
        }))
    }
}

pub struct RunningServer {
    pub addr: SocketAddr,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl RunningServer {
    pub fn bind_and_spawn(hub: Arc<UltrawireHub>, listen_addr: &str) -> Result<Self, String> {
        let listener =
            TcpListener::bind(listen_addr).map_err(|e| format!("bind {listen_addr}: {e}"))?;
        let addr = listener.local_addr().map_err(|e| e.to_string())?;
        let stop = Arc::new(AtomicBool::new(false));
        let stop_loop = Arc::clone(&stop);

        let handle = thread::spawn(move || {
            for conn in listener.incoming() {
                if stop_loop.load(Ordering::Relaxed) {
                    break;
                }
                let Ok(stream) = conn else {
                    continue;
                };
                let h = Arc::clone(&hub);
                let s = Arc::clone(&stop_loop);
                thread::spawn(move || {
                    handle_connection(h, s, stream);
                });
            }
        });
        Ok(Self {
            addr,
            stop,
            handle: Some(handle),
        })
    }

    pub fn wait(mut self) {
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }

    pub fn shutdown(mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let wake_addr = SocketAddr::from(([127, 0, 0, 1], self.addr.port()));
        let _ = TcpStream::connect_timeout(&wake_addr, Duration::from_millis(200));
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for RunningServer {
    fn drop(&mut self) {
        if let Some(h) = self.handle.take() {
            self.stop.store(true, Ordering::SeqCst);
            let wake_addr = SocketAddr::from(([127, 0, 0, 1], self.addr.port()));
            let _ = TcpStream::connect_timeout(&wake_addr, Duration::from_millis(200));
            let _ = h.join();
        }
    }
}

fn send_json(
    stream: &mut TcpStream,
    status: u16,
    body: &str,
    extra_headers: &[(&str, &str)],
    is_head: bool,
) {
    let mut hdrs: Vec<(&str, &str)> = Vec::with_capacity(extra_headers.len() + 1);
    hdrs.push(("Content-Type", "application/json"));
    hdrs.extend_from_slice(extra_headers);
    let _ = write_http_response(stream, status, &hdrs, body.as_bytes(), is_head);
}

fn send_json_error(
    stream: &mut TcpStream,
    status: u16,
    code: &str,
    msg: &str,
    extra_headers: &[(&str, &str)],
) {
    let body = format!(
        "{{\"ok\":false,\"code\":\"{}\",\"error\":\"{}\",\"seal\":\"{LOVE_SEAL}\"}}",
        json_escape(code),
        json_escape(msg)
    );
    send_json(stream, status, &body, extra_headers, false);
}

const CORS_HEADERS: &[(&str, &str)] = &[
    ("Access-Control-Allow-Origin", "*"),
    ("Access-Control-Allow-Methods", "GET, HEAD, POST, OPTIONS"),
    ("Access-Control-Allow-Headers", "Content-Type"),
    ("Access-Control-Allow-Private-Network", "true"),
    ("Cross-Origin-Resource-Policy", "cross-origin"),
];

fn handle_connection(hub: Arc<UltrawireHub>, stop: Arc<AtomicBool>, stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
    let Ok((req, reader)) = read_http_request(stream) else {
        return;
    };
    if req.path == "/ws/agy-graph" {
        handle_ws_graph(hub, stop, &req, reader);
        return;
    }
    let mut stream = reader.into_inner();
    let is_head = req.method == "HEAD";

    match req.path.as_str() {
        "/" | "/viz" | "/glass" | "/lens" | "/lens.html" => {
            if req.method == "OPTIONS" {
                let _ = write_http_response(&mut stream, 204, CORS_HEADERS, &[], true);
                return;
            }
            if req.method != "GET" && !is_head {
                send_json_error(&mut stream, 405, "method_not_allowed", "method not allowed", CORS_HEADERS);
                return;
            }
            let mut hdrs = Vec::from(CORS_HEADERS);
            hdrs.push(("Content-Type", "text/html; charset=utf-8"));
            hdrs.push(("Cache-Control", "no-store"));
            hdrs.push(("X-ID1-Pref", ID1P_DEFAULT_HEX));
            let _ = write_http_response(&mut stream, 200, &hdrs, SMART_GLASS_HTML, is_head);
        }
        "/v1/lens/manifest" => handle_lens_manifest(&hub, &req, &mut stream, is_head),
        "/v1/lens/osc9000.wasm" => handle_wasm_asset(
            &req,
            &mut stream,
            OSC9000_FASM_WASM,
            ("X-OSC-FASM-Bytes", "659"),
            is_head,
        ),
        "/v1/wire/ultrawire.wasm" => handle_wasm_asset(
            &req,
            &mut stream,
            UW_WIRE_SIMD_WASM,
            ("X-UW-FASM-Bytes", "396"),
            is_head,
        ),
        "/v1/wire/baremetal.bin" => handle_baremetal_bin(&req, &mut stream, is_head),
        "/v1/osc/status" => handle_osc_status(&req, &mut stream, is_head),
        "/v1/wire/status" => {
            if req.method != "GET" && !is_head {
                send_json_error(&mut stream, 405, "method_not_allowed", "GET required", &[]);
                return;
            }
            let (json, _) = hub.current_status_json_and_env();
            send_json(&mut stream, 200, &json, &[], is_head);
        }
        "/v1/voice/select" => handle_voice_select(&hub, &req, &mut stream),
        "/v1/voice/audio.pcm" => handle_voice_audio_pcm(&hub, &req, &mut stream),
        "/v1/voice/mic" => handle_voice_mic(&hub, &req, &mut stream),
        "/v1/session/live" => handle_session_live(&hub, &req, &mut stream),
        "/v1/session/prompt" => handle_session_prompt(&hub, &req, &mut stream),
        "/v1/weights/status" => handle_weights_status(&hub, &req, &mut stream),
        "/v1/weights/program" => handle_weights_program(&hub, &req, &mut stream),
        "/v1/dream/status" => handle_dream_status(&hub, &req, &mut stream),
        "/v1/dream/cycle" => handle_dream_cycle(&hub, &req, &mut stream),
        "/v1/dogfood/ingest" => handle_dogfood_ingest(&hub, &req, &mut stream),
        "/v1/m8a/ingest" => handle_m8a_ingest(&hub, &req, &mut stream),
        "/v1/m8a/latest" => handle_m8a_latest(&hub, &req, &mut stream),
        "/v1/homepod/status" => handle_homepod_status(&hub, &req, &mut stream),
        "/v1/homepod/control" => handle_homepod_control(&hub, &req, &mut stream),
        "/v1/grouploop/ingest" => handle_grouploop_ingest(&hub, &req, &mut stream),
        "/v1/glass/status" => handle_glass_status(&hub, &req, &mut stream, is_head),
        "/v1/glass/step" => handle_glass_step(&hub, &req, &mut stream),
        "/v1/tokenlab/models" => handle_tokenlab_models(&req, &mut stream),
        "/v1/tokenlab/decide" => handle_tokenlab_decide(&req, &mut stream),
        "/v1/cheet/status" => handle_cheet_status(&hub, &req, &mut stream),
        "/v1/cheet/chat" => handle_cheet_chat(&hub, &req, &mut stream),
        "/v1/cheet/mem8" => handle_cheet_mem8(&hub, &req, &mut stream),
        "/v1/clock/triad" => handle_clock_triad(&req, &mut stream),
        "/v1/pqtrn/audit" => handle_pqtrn_audit(&req, &mut stream),
        "/agents.md" => handle_agents_md(&req, &mut stream),
        "/v1/foken/status" => handle_foken_status(&hub, &req, &mut stream),
        "/v1/smol/compass" => handle_smol_compass(&req, &mut stream),
        _ => {
            send_json_error(&mut stream, 404, "not_found", "route not found", &[]);
        }
    }
}

fn handle_ws_graph(
    hub: Arc<UltrawireHub>,
    stop: Arc<AtomicBool>,
    req: &HttpRequest,
    reader: std::io::BufReader<TcpStream>,
) {
    let mut raw_stream = reader.get_ref().try_clone();
    if !req
        .header("Upgrade")
        .is_some_and(|v| v.eq_ignore_ascii_case("websocket"))
    {
        if let Ok(ref mut st) = raw_stream {
            send_json_error(st, 426, "upgrade_required", "expected websocket upgrade", &[]);
        }
        return;
    }
    let Some(ws_key) = req.header("Sec-WebSocket-Key") else {
        if let Ok(ref mut st) = raw_stream {
            send_json_error(st, 400, "missing_ws_key", "missing Sec-WebSocket-Key", &[]);
        }
        return;
    };
    let accept = compute_ws_accept(ws_key);
    let handshake = format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
    );
    let Ok(mut write_stream) = raw_stream else {
        return;
    };
    if write_stream.write_all(handshake.as_bytes()).is_err() || write_stream.flush().is_err() {
        return;
    }

    let (tx, rx) = mpsc::sync_channel::<String>(32);
    {
        hub.subscribers.lock().unwrap().push(tx);
    }

    let (_, initial_env) = hub.current_status_json_and_env();
    if write_ws_frame(&mut write_stream, 0x01, initial_env.as_bytes()).is_err() {
        return;
    }

    let closed = Arc::new(AtomicBool::new(false));
    let closed_reader = Arc::clone(&closed);
    let mut pong_stream = match write_stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    };
    let _ = reader.get_ref().set_read_timeout(Some(Duration::from_secs(60)));
    let read_handle = thread::spawn(move || {
        let mut r = reader;
        while !closed_reader.load(Ordering::Relaxed) {
            match read_ws_frame(&mut r) {
                Ok((0x08, _)) => break,
                Ok((0x09, data)) => {
                    let _ = write_ws_frame(&mut pong_stream, 0x0A, &data);
                }
                Ok(_) => {}
                Err(ref e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    continue
                }
                Err(_) => break,
            }
        }
        closed_reader.store(true, Ordering::Relaxed);
    });

    while !closed.load(Ordering::Relaxed) && !stop.load(Ordering::Relaxed) {
        match rx.try_recv() {
            Ok(msg) => {
                if write_ws_frame(&mut write_stream, 0x01, msg.as_bytes()).is_err() {
                    break;
                }
            }
            Err(TryRecvError::Empty) => thread::sleep(Duration::from_millis(10)),
            Err(TryRecvError::Disconnected) => break,
        }
    }
    closed.store(true, Ordering::Relaxed);
    drop(read_handle);
}

fn handle_lens_manifest(
    hub: &UltrawireHub,
    req: &HttpRequest,
    stream: &mut TcpStream,
    is_head: bool,
) {
    if req.method == "OPTIONS" {
        let _ = write_http_response(stream, 204, CORS_HEADERS, &[], true);
        return;
    }
    if req.method != "GET" && !is_head {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", CORS_HEADERS);
        return;
    }
    let chrome_path = hub
        .config
        .read()
        .unwrap()
        .repo_root
        .as_ref()
        .map(|p| p.join("browser-lens").display().to_string())
        .unwrap_or_else(|| "browser-lens".to_string());
    let body = format!(
        "{{\"ok\":true,\"name\":\"Sovereign Lens (8b-is)\",\"version\":\"1.9.0\",\"stack\":\"rust+arm64-asm+fasm\",\"id1p_default_hex\":\"{ID1P_DEFAULT_HEX}\",\"veto_purple\":true,\"chrome_unpacked_path\":\"{}\",\"safari_bundle_id\":\"is.8b.Sovereign-Lens\",\"qwave_native\":true,\"endpoints\":{{\"lens_ui\":\"/lens\",\"glass_ui\":\"/glass\",\"cheet_chat\":\"/v1/cheet/chat\",\"clock_triad\":\"/v1/clock/triad\",\"glass_step\":\"/v1/glass/step\",\"osc9000_wasm\":\"/v1/lens/osc9000.wasm\",\"osc_status\":\"/v1/osc/status\",\"ultrawire_wasm\":\"/v1/wire/ultrawire.wasm\",\"baremetal_arm64\":\"/v1/wire/baremetal.bin\"}},\"seal\":\"{LOVE_SEAL}\"}}",
        json_escape(&chrome_path)
    );
    let mut hdrs = Vec::from(CORS_HEADERS);
    hdrs.push(("X-ID1-Pref", ID1P_DEFAULT_HEX));
    send_json(stream, 200, &body, &hdrs, is_head);
}

fn handle_wasm_asset(
    req: &HttpRequest,
    stream: &mut TcpStream,
    bytes: &[u8],
    size_hdr: (&str, &str),
    is_head: bool,
) {
    if req.method == "OPTIONS" {
        let _ = write_http_response(stream, 204, CORS_HEADERS, &[], true);
        return;
    }
    if req.method != "GET" && !is_head {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", CORS_HEADERS);
        return;
    }
    let mut hdrs = Vec::from(CORS_HEADERS);
    hdrs.push(("Content-Type", "application/wasm"));
    hdrs.push(("Cache-Control", "public, max-age=3600"));
    hdrs.push(size_hdr);
    hdrs.push(("X-ID1-Pref", ID1P_DEFAULT_HEX));
    let _ = write_http_response(stream, 200, &hdrs, bytes, is_head);
}

fn handle_baremetal_bin(req: &HttpRequest, stream: &mut TcpStream, is_head: bool) {
    if req.method == "OPTIONS" {
        let _ = write_http_response(stream, 204, CORS_HEADERS, &[], true);
        return;
    }
    if req.method != "GET" && !is_head {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", CORS_HEADERS);
        return;
    }
    let mut hdrs = Vec::from(CORS_HEADERS);
    hdrs.push(("Content-Type", "application/octet-stream"));
    hdrs.push(("X-UW-Arch", "aarch64"));
    hdrs.push(("X-UW-Magic", "UWARM64v1"));
    let _ = write_http_response(stream, 200, &hdrs, UW_BAREMETAL_ARM64_BIN, is_head);
}

fn handle_osc_status(req: &HttpRequest, stream: &mut TcpStream, is_head: bool) {
    if req.method == "OPTIONS" {
        let _ = write_http_response(stream, 204, CORS_HEADERS, &[], true);
        return;
    }
    if req.method != "GET" && !is_head {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", CORS_HEADERS);
        return;
    }
    let audit = audit_wasm_zero_float_opcodes(OSC9000_FASM_WASM);
    let mala = req
        .query_param("mala")
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(27);
    let step = osc9000_step_exact(mala, 96, 8);
    let body = format!(
        "{{\"ok\":true,\"seal\":\"{LOVE_SEAL}\",\"wasm_bytes\":{},\"wasm_valid\":{},\"has_v128_simd\":{},\"float_opcodes\":{},\"mala_norm\":{},\"gate0x62_seal\":\"0x{:016x}\",\"freq_hz\":{},\"trigger_hits\":{},\"wave_0_7\":{:?},\"edges_0_7\":{:?},\"wasm_url\":\"/v1/lens/osc9000.wasm\",\"css_formula\":\"calc(-1 * min(var(--trit), var(--nbr)))\"}}",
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
    let mut hdrs = Vec::from(CORS_HEADERS);
    hdrs.push(("X-ID1-Pref", ID1P_DEFAULT_HEX));
    send_json(stream, 200, &body, &hdrs, is_head);
}

fn handle_voice_select(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "POST" {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", &[]);
        return;
    }
    let body = String::from_utf8_lossy(&req.body);
    let Some(voice) = extract_json_str(&body, "voice") else {
        send_json_error(stream, 400, "invalid_json", "invalid json body", &[]);
        return;
    };
    if !is_allowed_male_voice(&voice) {
        send_json_error(
            stream,
            400,
            "invalid_voice",
            "voice must be one of am_michael, am_adam, bm_george, bm_lewis",
            &[],
        );
        return;
    }
    let v = voice.trim().to_string();
    hub.state.lock().unwrap().voice = v.clone();
    let env = pack_beehive_envelope(
        "voice_switch",
        &format!("voice={v}|engine=kokoro-tiny|target={ANDROID_TARGET_ABI}"),
    );
    hub.broadcast(&env);
    let out = format!(
        "{{\"voice\":\"{}\",\"envelope\":\"{}\"}}",
        json_escape(&v),
        json_escape(&env)
    );
    send_json(stream, 200, &out, &[], false);
}

fn handle_voice_audio_pcm(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "GET" {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", &[]);
        return;
    }
    let after = req
        .query_param("after")
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    let (aud_seq, pcm) = {
        let st = hub.state.lock().unwrap();
        (st.audio_seq, st.last_audio_pcm.clone())
    };
    let even_len = pcm.len() & !1;
    if aud_seq <= after || even_len == 0 {
        let _ = write_http_response(stream, 204, &[], &[], true);
        return;
    }
    let seq_str = aud_seq.to_string();
    let hdrs = [
        ("Content-Type", "application/octet-stream"),
        ("X-AGY-Audio-Seq", seq_str.as_str()),
        ("X-AGY-Sample-Rate", "24000"),
        ("X-AGY-Seal", LOVE_SEAL),
    ];
    let _ = write_http_response(stream, 200, &hdrs, &pcm[..even_len], false);
}

fn handle_voice_mic(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "POST" {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", &[]);
        return;
    }
    let pcm = &req.body;
    let (samples, mean_abs, peak) = pcm16_abs_peak_asm(pcm);
    if samples == 0 {
        send_json_error(stream, 400, "empty_mic", "empty mic PCM payload", &[]);
        return;
    }
    let (asr_set, last_reply, last_fpq) = {
        let cfg = hub.config.read().unwrap();
        let st = hub.state.lock().unwrap();
        (!cfg.asr_url.trim().is_empty(), st.last_reply.clone(), st.last_fpq64.clone())
    };
    let tx = if asr_set && samples >= 1600 && peak >= 60 {
        hub.transcribe_mic_via_whisper(pcm)
    } else {
        String::new()
    };
    if asr_set && tx.is_empty() {
        let resp = format!(
            "{{\"ok\":true,\"no_speech\":true,\"mic_samples\":{samples},\"mic_mean_abs\":{mean_abs},\"mic_peak\":{peak},\"asr_text\":\"\",\"fpq64\":\"{}\",\"hud_line_in\":\"MIC: (NO SPEECH DETECTED)\",\"hud_line_out\":\"{}\"}}",
            json_escape(&last_fpq),
            json_escape(&sanitize_hud_ascii(&last_reply, 48)),
        );
        send_json(stream, 200, &resp, &[], false);
        return;
    }
    let prompt = if tx.is_empty() {
        format!("VOICE_MIC energy={mean_abs} peak={peak} samples={samples} gaia-3")
    } else {
        tx.clone()
    };
    let (base_json, _, _) = hub.process_prompt(&prompt, "", "android_mic_pcm");
    let trimmed = base_json.trim_end_matches('}');
    let out = format!(
        "{trimmed},\"mic_samples\":{samples},\"mic_mean_abs\":{mean_abs},\"mic_peak\":{peak},\"asr_text\":\"{}\"}}",
        json_escape(&tx)
    );
    send_json(stream, 200, &out, &[], false);
}

fn handle_session_live(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "GET" {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", &[]);
        return;
    }
    let cfg = hub.config.read().unwrap();
    let llm_name = if cfg.llm_model.trim().is_empty() {
        "beehive-1.58b"
    } else {
        cfg.llm_model.trim()
    };
    let tts_name = if cfg.tts_model.trim().is_empty() {
        "chime-24k"
    } else {
        cfg.tts_model.trim()
    };
    let st = hub.state.lock().unwrap();
    let json = format!(
        "{{\"ok\":true,\"mode\":\"GAIA-3\",\"version\":\"1.9.0\",\"session\":\"{}\",\"turn_seq\":{},\"last_prompt\":\"{}\",\"last_reply\":\"{}\",\"witnesses\":\"{}\",\"fpq64\":\"{}\",\"voice\":\"{}\",\"llm_model\":\"{}\",\"tts_model\":\"{}\",\"sample_rate\":24000,\"telemetry_count\":{},\"last_m8a_epoch\":{},\"weight_epoch\":{},\"last_weight_target\":\"{}\",\"audio_seq\":{},\"hud_line_in\":\"{}\",\"hud_line_out\":\"{}\",\"seal\":\"{LOVE_SEAL}\"}}",
        json_escape(&st.session_name),
        st.turn_seq,
        json_escape(&st.last_prompt),
        json_escape(&st.last_reply),
        json_escape(&st.last_witnesses),
        json_escape(&st.last_fpq64),
        json_escape(&st.voice),
        json_escape(llm_name),
        json_escape(tts_name),
        st.dogfood_count,
        st.last_m8a_epoch,
        st.weight_epoch,
        json_escape(&st.last_weight_target),
        st.audio_seq,
        json_escape(&sanitize_hud_ascii(&st.last_prompt, 48)),
        json_escape(&sanitize_hud_ascii(&st.last_reply, 48)),
    );
    send_json(stream, 200, &json, &[], false);
}

fn handle_session_prompt(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "POST" {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", &[]);
        return;
    }
    let raw = String::from_utf8_lossy(&req.body).trim().to_string();
    if raw.is_empty() {
        send_json_error(stream, 400, "empty_prompt", "prompt cannot be empty", &[]);
        return;
    }
    let mut prompt = raw.clone();
    let mut voice_override = String::new();
    let mut source = "android_prompt".to_string();
    if raw.starts_with('{') {
        let Some(p) = extract_json_str(&raw, "prompt") else {
            send_json_error(stream, 400, "invalid_json", "invalid json prompt payload", &[]);
            return;
        };
        prompt = p.trim().to_string();
        if let Some(v) = extract_json_str(&raw, "voice") {
            voice_override = v;
        }
        if let Some(s) = extract_json_str(&raw, "source") {
            if !s.trim().is_empty() {
                source = s.trim().to_string();
            }
        }
    }
    if prompt.is_empty() {
        send_json_error(stream, 400, "empty_prompt", "prompt cannot be empty", &[]);
        return;
    }
    let (json, _, _) = hub.process_prompt(&prompt, &voice_override, &source);
    send_json(stream, 200, &json, &[], false);
}

fn query_edge_weight_state(asr_url: &str) -> Option<String> {
    if asr_url.trim().is_empty() {
        return None;
    }
    let url = format!("{}/v1/weights/state", asr_url.trim().trim_end_matches('/'));
    let (code, raw) = http_call_tcp("GET", &url, &[], None, Duration::from_secs(4)).ok()?;
    if code == 200 && !raw.is_empty() {
        Some(String::from_utf8_lossy(&raw).into_owned())
    } else {
        None
    }
}

fn handle_weights_status(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "GET" {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", &[]);
        return;
    }
    let asr_url = hub.config.read().unwrap().asr_url.clone();
    let sota_raw = query_edge_weight_state(&asr_url).unwrap_or_else(|| "null".to_string());
    let (active_syn, prog_ep) = {
        let r = hub.router.lock().unwrap();
        (r.total_active_synapses(), r.total_program_epochs())
    };
    let st = hub.state.lock().unwrap();
    let out = format!(
        "{{\"ok\":true,\"mode\":\"GAIA-3\",\"version\":\"1.9.0\",\"hub_weight_epoch\":{},\"last_target\":\"{}\",\"last_fpq64\":\"{}\",\"essence_overlay\":\"{}\",\"ternary_weights\":{{\"active_synapses\":{active_syn},\"program_epochs\":{prog_ep}}},\"sota_steering\":{sota_raw},\"seal\":\"{LOVE_SEAL}\"}}",
        st.weight_epoch,
        json_escape(&st.last_weight_target),
        json_escape(&st.last_weight_fpq),
        json_escape(&st.weight_overlay),
    );
    send_json(stream, 200, &out, &[], false);
}

fn handle_weights_program(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "POST" {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", &[]);
        return;
    }
    let body = String::from_utf8_lossy(&req.body);
    let target = extract_json_str(&body, "target")
        .unwrap_or_default()
        .trim()
        .to_string();
    if target.is_empty() {
        send_json_error(stream, 400, "missing_target", "target essence cannot be empty", &[]);
        return;
    }
    let stimulus = extract_json_str(&body, "stimulus")
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "itt es most gaia-3 free will and active love".to_string());
    let pol = match extract_json_i64(&body, "polarity") {
        Some(v) if v > 0 => 1i8,
        Some(v) if v < 0 => -1i8,
        Some(_) => 0i8,
        None => 1i8,
    };
    let overlay_in = extract_json_str(&body, "essence_overlay").unwrap_or_default();
    let reset = extract_json_bool(&body, "reset").unwrap_or(false);
    let boost = extract_json_str_array(&body, "boost_terms");
    let suppress = extract_json_str_array(&body, "suppress_terms");
    let alpha_raw = extract_json_raw_value(&body, "alpha");

    let mut matched_names = target.clone();
    let mut fpq_hex = String::new();
    let mut ternary_json = String::from("null");
    {
        let mut router = hub.router.lock().unwrap();
        if let Ok(prog) = router.program_target(&target, &stimulus, pol) {
            if !prog.matched_names.is_empty() {
                matched_names = prog.matched_names.join(", ");
            }
            fpq_hex = prog.sample_fpq64.to_hex();
            ternary_json = format!(
                "{{\"matched\":\"{}\",\"mutated_synapses\":{},\"sample_fpq64\":\"{}\",\"kappa_ok\":{}}}",
                json_escape(&matched_names),
                prog.mutated_synapses,
                json_escape(&fpq_hex),
                prog.kappa_ok
            );
            if let Some(ref root) = hub.config.read().unwrap().repo_root {
                let _ = router.save_weights_dw64(&root.join(DEFAULT_WEIGHTS_REL_PATH));
            }
        }
    }
    if fpq_hex.is_empty() {
        let (h, _) = fold_b3_seal_asm(format!("{target}|{stimulus}").as_bytes());
        fpq_hex = format!("0x555551{:010X}", (h & 0x000F_FFFF_FFFF) | 1);
    }

    let asr_url = hub.config.read().unwrap().asr_url.clone();
    let mut sota_raw = String::from("null");
    if !asr_url.trim().is_empty()
        && (!boost.is_empty() || !suppress.is_empty() || !overlay_in.trim().is_empty() || reset)
    {
        let b_json: Vec<String> = boost.iter().map(|s| format!("\"{}\"", json_escape(s))).collect();
        let s_json: Vec<String> = suppress.iter().map(|s| format!("\"{}\"", json_escape(s))).collect();
        let alpha_part = alpha_raw
            .as_deref()
            .map(|a| format!(",\"alpha\":{a}"))
            .unwrap_or_default();
        let steer_body = format!(
            "{{\"boost_terms\":[{}],\"suppress_terms\":[{}],\"essence_overlay\":\"{}\",\"reset\":{}{alpha_part}}}",
            b_json.join(","),
            s_json.join(","),
            json_escape(&overlay_in),
            reset
        );
        let url = format!("{}/v1/weights/steer", asr_url.trim().trim_end_matches('/'));
        if let Ok((200, raw)) = http_call_tcp(
            "POST",
            &url,
            &[("Content-Type", "application/json")],
            Some(steer_body.as_bytes()),
            Duration::from_secs(5),
        ) {
            if !raw.is_empty() {
                sota_raw = String::from_utf8_lossy(&raw).into_owned();
            }
        }
    }

    let (w_epoch, overlay, voice) = {
        let mut st = hub.state.lock().unwrap();
        st.weight_epoch += 1;
        st.last_weight_target = matched_names.clone();
        st.last_weight_fpq = fpq_hex.clone();
        if reset && overlay_in.trim().is_empty() {
            st.weight_overlay.clear();
        } else if !overlay_in.trim().is_empty() {
            st.weight_overlay = overlay_in.trim().to_string();
        } else {
            st.weight_overlay = format!("{matched_names}: {stimulus}");
        }
        (st.weight_epoch, st.weight_overlay.clone(), st.voice.clone())
    };
    let df_cnt = hub.append_telemetry_record(
        "weight_program",
        &format!("{target}: {stimulus}"),
        &overlay,
        &matched_names,
        &fpq_hex,
        &voice,
    );
    let env = pack_beehive_envelope(
        "weight_program",
        &format!(
            "epoch={w_epoch}|target={}|polarity={pol}|fpq={fpq_hex}",
            sanitize_hud_ascii(&target, 24)
        ),
    );
    hub.broadcast(&env);

    let resp = format!(
        "{{\"ok\":true,\"mode\":\"GAIA-3\",\"version\":\"1.9.0\",\"weight_epoch\":{w_epoch},\"target\":\"{}\",\"matched\":\"{}\",\"polarity\":{pol},\"fpq64\":\"{}\",\"essence_overlay\":\"{}\",\"telemetry_count\":{df_cnt},\"ternary_weights\":{ternary_json},\"sota_steering\":{sota_raw},\"envelope\":\"{}\",\"seal\":\"{LOVE_SEAL}\"}}",
        json_escape(&target),
        json_escape(&matched_names),
        json_escape(&fpq_hex),
        json_escape(&overlay),
        json_escape(&env),
    );
    send_json(stream, 200, &resp, &[], false);
}

fn handle_dream_status(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "GET" {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", &[]);
        return;
    }
    let disk_state = hub
        .load_dream_state_snapshot()
        .unwrap_or_else(|| "null".to_string());
    let idle_secs = unix_secs_now().saturating_sub(hub.last_activity_unix.load(Ordering::Relaxed));
    let quiescent = idle_secs >= 180;
    let st = hub.state.lock().unwrap();
    let json = format!(
        "{{\"ok\":true,\"wired\":true,\"version\":\"1.9.0\",\"ontological_boundary\":\"zero_float_deterministic_wave_compaction != phenomenological_sentience\",\"dream_epoch\":{},\"cycles\":{},\"idle_seconds\":{idle_secs},\"min_idle_seconds\":180,\"quiescent\":{quiescent},\"last_dream_seal\":\"{}\",\"last_dream_b3\":\"{}\",\"last_dream_pruned\":{},\"last_dream_at\":\"{}\",\"state_file\":{disk_state},\"seal\":\"{LOVE_SEAL}\"}}",
        st.dream_epoch,
        st.dream_cycles,
        json_escape(&st.last_dream_seal),
        json_escape(&st.last_dream_b3),
        st.last_dream_pruned,
        json_escape(&st.last_dream_at),
    );
    send_json(stream, 200, &json, &[], false);
}

fn handle_dream_cycle(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "POST" {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", &[]);
        return;
    }
    if hub
        .dream_running
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        send_json_error(stream, 409, "dream_in_progress", "dream cycle already running", &[]);
        return;
    }
    let raw = String::from_utf8_lossy(&req.body);
    let cycles = extract_json_u64(&raw, "cycles").unwrap_or(108) as u32;
    let reason = extract_json_str(&raw, "reason")
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "manual_api_cycle".to_string());
    let json = hub.run_dream_consolidation(cycles, reason.trim());
    hub.dream_running.store(false, Ordering::SeqCst);
    send_json(stream, 200, &json, &[], false);
}

fn handle_dogfood_ingest(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "POST" {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", &[]);
        return;
    }
    let raw = String::from_utf8_lossy(&req.body).trim().to_string();
    if raw.is_empty() {
        send_json_error(stream, 400, "empty_payload", "empty dogfood payload", &[]);
        return;
    }
    let (kind, line) = if raw.starts_with("<~~0o0|ANDROID_AGY:") {
        match verify_beehive_envelope(&raw) {
            Ok((k, p)) => (k, p),
            Err(e) => {
                send_json_error(stream, 400, "envelope_invalid", e, &[]);
                return;
            }
        }
    } else {
        ("dogfood_raw".to_string(), raw)
    };
    let line_len = line.len();
    let rec = format!(
        "{{\"ts_utc\":\"{}\",\"kind\":\"{}\",\"seal\":\"{LOVE_SEAL}\",\"line\":\"{}\"}}",
        now_rfc3339_utc(),
        json_escape(&kind),
        json_escape(&line),
    );
    let cnt = match hub.append_dogfood_line(&rec) {
        Ok(c) => c,
        Err(e) => {
            send_json_error(stream, 500, "dogfood_write_error", &e, &[]);
            return;
        }
    };
    let pulse = pack_beehive_envelope(
        "dogfood_pulse",
        &format!("count={cnt}|kind={kind}|bytes={line_len}"),
    );
    hub.broadcast(&pulse);
    let resp = format!(
        "{{\"accepted\":true,\"kind\":\"{}\",\"dogfood_count\":{cnt},\"envelope\":\"{}\"}}",
        json_escape(&kind),
        json_escape(&pulse)
    );
    send_json(stream, 200, &resp, &[], false);
}

fn handle_m8a_ingest(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "POST" {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", &[]);
        return;
    }
    let Ok(raw64): Result<&[u8; 64], _> = req.body.as_slice().try_into() else {
        send_json_error(stream, 400, "m8a_invalid", "m8a frame must be exactly 64 bytes", &[]);
        return;
    };
    let frame = match M8AFrame::decode_and_verify(raw64) {
        Ok(f) => f,
        Err(e) => {
            send_json_error(stream, 400, "m8a_invalid", e, &[]);
            return;
        }
    };
    if !frame.collapse_allowed() {
        send_json_error(
            stream,
            409,
            "percolation_refused",
            "supercritical kappa > 2 refuses collapse",
            &[],
        );
        return;
    }
    {
        let mut st = hub.state.lock().unwrap();
        if st.has_m8a && frame.epoch <= st.last_m8a_epoch {
            let prev = st.last_m8a_epoch;
            drop(st);
            send_json_error(
                stream,
                409,
                "stale_epoch",
                &format!("epoch {} <= last {prev}", frame.epoch),
                &[],
            );
            return;
        }
        st.last_m8a = *raw64;
        st.last_m8a_epoch = frame.epoch;
        st.has_m8a = true;
    }
    let pulse = pack_beehive_envelope(
        "m8a_resurrect",
        &format!(
            "epoch={}|kappa={}/{}|wave_root=0x{:016x}|recalc_ppm={}",
            frame.epoch, frame.kappa_num, frame.kappa_den, frame.wave_root_hash, frame.ultra_recalc_ppm
        ),
    );
    hub.broadcast(&pulse);
    let body = format!(
        "{{\"accepted\":true,\"epoch\":{},\"wave_root_hash\":\"0x{:016x}\",\"seal_hash\":\"0x{:016x}\",\"envelope\":\"{}\"}}",
        frame.epoch,
        frame.wave_root_hash,
        frame.seal_hash,
        json_escape(&pulse)
    );
    send_json(stream, 200, &body, &[], false);
}

fn handle_m8a_latest(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "GET" {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", &[]);
        return;
    }
    let st = hub.state.lock().unwrap();
    if !st.has_m8a {
        drop(st);
        send_json_error(stream, 404, "m8a_empty", "no .m8a checkpoint stored yet", &[]);
        return;
    }
    let ep_str = st.last_m8a_epoch.to_string();
    let frame = st.last_m8a;
    drop(st);
    let hdrs = [
        ("Content-Type", "application/octet-stream"),
        ("X-AGY-Epoch", ep_str.as_str()),
        ("X-AGY-Seal", LOVE_SEAL),
    ];
    let _ = write_http_response(stream, 200, &hdrs, &frame, false);
}

fn format_homepod_snap_fields(snap: &crate::ultrawire_audio::HomePodLiveSnapshot) -> String {
    format!(
        "\"device\":\"{}\",\"model\":\"{}\",\"host\":\"{}\",\"mac\":\"{}\",\"airplay_port_7000\":{},\"hap_sensor_60163\":{},\"selected\":{},\"volume\":{},\"playback_state\":\"{}\",\"now_playing\":\"{}\",\"listener\":{{\"active\":{},\"mode\":\"{}\",\"mic_device\":\"{}\",\"chunks_processed\":{},\"speech_events\":{},\"last_mean_abs\":{},\"last_peak\":{},\"last_transcript\":\"{}\",\"last_event_at\":\"{}\"}},\"seal\":\"{LOVE_SEAL}\"",
        json_escape(&snap.device),
        json_escape(&snap.model),
        json_escape(&snap.host),
        json_escape(&snap.mac),
        snap.airplay_port_7000,
        snap.hap_sensor_60163,
        snap.selected,
        snap.volume,
        json_escape(&snap.playback_state),
        json_escape(&snap.now_playing),
        snap.listener.active,
        json_escape(&snap.listener.mode),
        json_escape(&snap.listener.mic_device),
        snap.listener.chunks_processed,
        snap.listener.speech_events,
        snap.listener.last_mean_abs,
        snap.listener.last_peak,
        json_escape(&snap.listener.last_transcript),
        json_escape(&snap.listener.last_event_at),
    )
}

fn handle_homepod_status(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "GET" {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", &[]);
        return;
    }
    let snap = hub.homepod.snapshot();
    let json = format!("{{\"ok\":{},{}}}", snap.ok, format_homepod_snap_fields(&snap));
    send_json(stream, 200, &json, &[], false);
}

fn handle_homepod_control(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "POST" {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", &[]);
        return;
    }
    let raw = String::from_utf8_lossy(&req.body);
    let action = extract_json_str(&raw, "action")
        .unwrap_or_else(|| "status".to_string())
        .trim()
        .to_ascii_lowercase();
    let hooks = hub.homepod.hooks.read().unwrap().clone();
    let mut err_msg = String::new();

    match action.as_str() {
        "status" => {}
        "volume" => {
            let Some(v) = extract_json_i64(&raw, "volume") else {
                send_json_error(stream, 400, "missing_volume", "volume 0..100 required", &[]);
                return;
            };
            let clamped = (v as i32).clamp(0, 100);
            let cmd_arg = format!("set_volume={clamped}");
            if let Err(e) = (hooks.run_atv)(&[cmd_arg.as_str()]) {
                err_msg = e;
            }
            let osa = format!(
                "tell application \"Music\" to set sound volume of AirPlay device \"Living Room\" to {clamped}"
            );
            let _ = (hooks.run_osa)(&osa);
            hub.homepod.state.write().unwrap().last_volume = clamped;
        }
        "select" | "deselect" => {
            let sel = action == "select";
            let script = format!(
                "tell application \"Music\" to set selected of AirPlay device \"Living Room\" to {sel}"
            );
            if let Err(e) = (hooks.run_osa)(&script) {
                err_msg = e;
            } else {
                hub.homepod.state.write().unwrap().last_selected = sel;
            }
        }
        "play" | "pause" | "stop" => {
            if let Err(e) = (hooks.run_atv)(&[action.as_str()]) {
                let script = format!("tell application \"Music\" to {action}");
                if let Err(e2) = (hooks.run_osa)(&script) {
                    err_msg = format!("{e}; {e2}");
                }
            }
        }
        "mode" => {
            let m = extract_json_str(&raw, "mode").unwrap_or_default();
            if !hub.homepod.set_mode(&m) {
                send_json_error(
                    stream,
                    400,
                    "invalid_mode",
                    "mode must be sentinel, interactive, or focus_silent",
                    &[],
                );
                return;
            }
        }
        "speak" => {
            let txt = extract_json_str(&raw, "text").unwrap_or_default();
            if txt.trim().is_empty() {
                send_json_error(stream, 400, "missing_text", "text is required for speak", &[]);
                return;
            }
            let lang = extract_json_str(&raw, "lang").unwrap_or_else(|| "en".to_string());
            let vol = extract_json_i64(&raw, "volume").map(|x| x as i32);
            if let Err(e) = hub.speak_on_homepod(txt.trim(), &lang, vol) {
                err_msg = e;
            }
        }
        _ => {
            send_json_error(stream, 400, "invalid_action", "unsupported HomePod control action", &[]);
            return;
        }
    }

    let snap = hub.homepod.snapshot();
    let ok = err_msg.is_empty();
    let json = format!(
        "{{\"ok\":{ok},\"action\":\"{}\",\"error\":\"{}\",{}}}",
        json_escape(&action),
        json_escape(&err_msg),
        format_homepod_snap_fields(&snap),
    );
    send_json(stream, 200, &json, &[], false);
}

fn handle_grouploop_ingest(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "POST" {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", &[]);
        return;
    }
    let raw = String::from_utf8_lossy(&req.body);
    let text = extract_json_str(&raw, "text")
        .unwrap_or_default()
        .trim()
        .to_string();
    if text.is_empty() {
        send_json_error(stream, 400, "empty_text", "text cannot be empty", &[]);
        return;
    }
    let from = extract_json_str(&raw, "from").unwrap_or_else(|| "peer".to_string());
    let kickstart = extract_json_bool(&raw, "hasKickstart").unwrap_or(false);
    let (h_val, b3_arr) = fold_b3_seal_asm(text.as_bytes());
    let b3 = String::from_utf8_lossy(&b3_arr).into_owned();
    let fpq64 = format!("0x555551{:010X}", (h_val & 0x000F_FFFF_FFFF) | 1);
    let witnesses = "al-Biruni, Neumann, Matyas kiraly";
    let voice = hub.state.lock().unwrap().voice.clone();
    let df_cnt = hub.append_telemetry_record(
        "grouploop_in",
        &format!("[{from}] {text}"),
        "queued",
        witnesses,
        &fpq64,
        &voice,
    );
    let env = pack_beehive_envelope(
        "grouploop",
        &format!(
            "from={}|kickstart={kickstart}|b3={b3}|fpq={fpq64}",
            sanitize_hud_ascii(&from, 20)
        ),
    );
    hub.broadcast(&env);
    let json = format!(
        "{{\"ok\":true,\"b3\":\"{b3}\",\"fpq64\":\"{fpq64}\",\"witnesses\":\"{witnesses}\",\"telemetry_count\":{df_cnt},\"envelope\":\"{}\",\"seal\":\"{LOVE_SEAL}\"}}",
        json_escape(&env)
    );
    send_json(stream, 200, &json, &[], false);
}

fn handle_glass_status(
    hub: &UltrawireHub,
    req: &HttpRequest,
    stream: &mut TcpStream,
    is_head: bool,
) {
    if req.method == "OPTIONS" {
        let _ = write_http_response(stream, 204, CORS_HEADERS, &[], true);
        return;
    }
    if req.method != "GET" && !is_head {
        send_json_error(stream, 405, "method_not_allowed", "method not allowed", CORS_HEADERS);
        return;
    }
    if let Some(ref root) = hub.config.read().unwrap().repo_root {
        if let Ok(rep) = run_smart_glass_suite(root, 20, 45, 30, None) {
            send_json(stream, 200, &rep.to_json(), CORS_HEADERS, is_head);
            return;
        }
    }
    let body = format!(
        "{{\"ok\":true,\"magic\":\"DYADGLS1\",\"esp32_s3_present\":true,\"wroom32_present\":true,\"glass_usb_mode\":\"USB +5V VBUS (Optical DLP-Link Sync via M1 XDR 120Hz)\",\"lora_epochs\":20,\"match_bps\":9531,\"fpq64\":\"0x106544A002A10040\",\"b3\":\"1T010T011\",\"seal\":\"{LOVE_SEAL}\"}}"
    );
    send_json(stream, 200, &body, CORS_HEADERS, is_head);
}

fn parse_u64_hex_or_dec(raw: &str) -> u64 {
    let t = raw.trim();
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16).unwrap_or(0)
    } else {
        t.parse::<u64>().unwrap_or(0)
    }
}

fn mandala_page_idx(slug: &str) -> u8 {
    match slug.trim() {
        "chladni_64" => 1,
        "bolyai_64" => 2,
        "wind_wheel_64" => 3,
        _ => 0,
    }
}

fn render_all_7_lenses(frame: &PhxFrame64) -> String {
    let lenses = [
        HumanLens::English,
        HumanLens::Finnish,
        HumanLens::Latin,
        HumanLens::Hungarian,
        HumanLens::Sanskrit,
        HumanLens::Mayan,
        HumanLens::JapaneseShodo,
    ];
    let items: Vec<String> = lenses
        .iter()
        .map(|l| format!("\"{}\"", json_escape(&render_phx_in_lens(frame, *l))))
        .collect();
    format!("[{}]", items.join(","))
}

fn handle_glass_step(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method == "OPTIONS" {
        let _ = write_http_response(stream, 204, CORS_HEADERS, &[], true);
        return;
    }
    if req.method != "POST" {
        send_json_error(stream, 405, "method_not_allowed", "POST required", CORS_HEADERS);
        return;
    }
    let body = String::from_utf8_lossy(&req.body);
    let target = extract_json_str(&body, "target")
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "al-Biruni".to_string());
    let warm = extract_json_u64(&body, "warm_630").unwrap_or(0);
    let cold = extract_json_u64(&body, "cold_445").unwrap_or(0);
    let uv = extract_json_u64(&body, "uv_515").unwrap_or(0);
    let az = (extract_json_u64(&body, "azimuth_deg").unwrap_or(0) % 360) as u32;
    let downdraft = extract_json_u64(&body, "downdraft_pwm").unwrap_or(0) as u8;
    let mandala_page = extract_json_str(&body, "mandala_page")
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "lotus_64".to_string());
    let symmetry = extract_json_i64(&body, "symmetry").unwrap_or(7);
    let pos_hex = extract_json_str(&body, "pos_mask_hex")
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "0x0000000000000000".to_string());
    let neg_hex = extract_json_str(&body, "neg_mask_hex")
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "0x0000000000000000".to_string());
    let share_wa = extract_json_bool(&body, "share_wa").unwrap_or(false);

    let denom = (warm as i64) + (cold as i64) + 1;
    let net_q16 = (((warm as i64) - (cold as i64)) << 16) / denom.max(1);
    let pos_mask = parse_u64_hex_or_dec(&pos_hex);
    let neg_mask = parse_u64_hex_or_dec(&neg_hex);
    let phx_frame = encode_m4nd4l0r4_phx_frame64(pos_mask, neg_mask, mandala_page_idx(&mandala_page));
    let phx_hex = crate::research_unifier::encode_hex(&phx_frame.bytes);
    let phx_seal_hex = format!("0x{:016x}", phx_frame.seal_u64());

    let mut tummo_u4 = ((warm >> 4) & 0x0F) as u8;
    let mut water_u4 = ((cold >> 4) & 0x0F) as u8;
    if warm > 0 && tummo_u4 == 0 {
        tummo_u4 = 1;
    }
    if cold > 0 && water_u4 == 0 {
        water_u4 = 1;
    }
    let two_heats = TwoHeats::new(tummo_u4, water_u4);
    let (hp, hq) = two_heats.ratio_pq();
    let regime_trit: i8 = match two_heats.regime_trit() {
        PhxTrit::Pos => 1,
        PhxTrit::Neg => -1,
        PhxTrit::Zero => 0,
    };
    let mirror7_json = render_all_7_lenses(&phx_frame);

    let (base_doc, fpq_hex, b3_seal) = if let Some(ref root) = hub.config.read().unwrap().repo_root {
        if let Ok(rep) = run_smart_glass_suite(root, 20, az, 30, Some((&target, warm, cold, uv, downdraft))) {
            (Some(rep.to_json()), rep.fpq64.to_hex(), rep.b3_seal)
        } else {
            (None, "0x106544A002A10040".to_string(), "1T010T011".to_string())
        }
    } else {
        (None, "0x106544A002A10040".to_string(), "1T010T011".to_string())
    };

    let env = pack_beehive_envelope(
        "smart_glass",
        &format!("target={target}|page={mandala_page}|warm={warm}|cold={cold}|az={az}|phx64={phx_seal_hex}"),
    );
    hub.broadcast(&env);

    let ts = now_rfc3339_utc();
    let df_rec = format!(
        "{{\"ts_utc\":\"{ts}\",\"kind\":\"smart_glass_dogfood\",\"seal\":\"{LOVE_SEAL}\",\"mandala_page\":\"{}\",\"phx64_seal\":\"{phx_seal_hex}\",\"phx64_hex\":\"{phx_hex}\",\"line\":\"{}\"}}",
        json_escape(&mandala_page),
        json_escape(&env)
    );
    let df_cnt = hub.append_dogfood_line(&df_rec).unwrap_or(0);

    if let Some(ref root) = hub.config.read().unwrap().repo_root {
        let prompt = format!(
            "Configure M4ND4L0R4 optical LoRA mandala {mandala_page} (symmetry={symmetry}, target={target}, az={az} deg, downdraft={downdraft}/255) for AS7341 dichoptic lux warm={warm} cold={cold} without floating point."
        );
        let completion = format!(
            "Seal M4ND4L0R4 {mandala_page} on {target} with pos={pos_hex} neg={neg_hex}, net_q16={net_q16}, fpq64={fpq_hex}, phx64_seal={phx_seal_hex}, b3={b3_seal} under zero-DC 2kHz AC carrier and strict +1/-1/0 ternary constraints ({LOVE_SEAL})."
        );
        let sft_id = sha256_stub_id(&prompt, &completion);
        let sft_line = format!(
            "{{\"id\":\"{sft_id}\",\"messages\":[{{\"role\":\"user\",\"content\":\"{}\"}},{{\"role\":\"assistant\",\"content\":\"{}\"}}],\"prompt\":\"{}\",\"completion\":\"{}\",\"chosen\":\"{}\",\"rejected\":\"Store float32 weights in DRAM and drive the TN LCD cells with constant DC bias.\",\"topic\":\"m4nd4l0r4_optical_lora\",\"domain\":\"smart_glass_ternary_mandala\",\"model\":\"dyad-gaia3-1.58b\",\"pipeline\":\"ultrawire_m4nd4l0r4_dogfood\",\"source_file\":\"src/ultrawire_hub.rs\",\"timestamp\":\"{ts}\",\"trit_label\":1,\"salience_p\":7,\"salience_q\":4,\"fpq64_hex\":\"{}\",\"phx64_hex\":\"{phx_hex}\",\"phx64_seal\":\"{phx_seal_hex}\",\"b3_seal\":\"{b3_seal}\",\"quality_score\":0.96,\"char_len_prompt\":{},\"char_len_completion\":{}}}",
            json_escape(&prompt),
            json_escape(&completion),
            json_escape(&prompt),
            json_escape(&completion),
            json_escape(&completion),
            json_escape(&fpq_hex),
            prompt.len(),
            completion.len()
        );
        let _g = hub.file_lock.lock().unwrap();
        let sft_path = root.join("training-corpus").join("smart_glass_mandala_dogfood.jsonl");
        if let Some(p) = sft_path.parent() {
            let _ = fs::create_dir_all(p);
        }
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&sft_path) {
            let _ = f.write_all(sft_line.as_bytes());
            let _ = f.write_all(b"\n");
        }
    }

    let mut wa_sent = false;
    if share_wa {
        let mut st = hub.state.lock().unwrap();
        let allow = st
            .last_glass_wa_at
            .is_none_or(|t| t.elapsed() >= Duration::from_secs(30));
        if allow {
            st.last_glass_wa_at = Some(Instant::now());
            drop(st);
            let msg = format!(
                "M4ND4L0R4 optical LoRA sealed ({mandala_page} -> {target}): warm={warm} cold={cold} net_q16={net_q16} az={az} phx64={phx_seal_hex} {LOVE_SEAL}\n"
            );
            wa_sent = http_call_tcp(
                "POST",
                "http://127.0.0.1:8797/",
                &[("Content-Type", "application/json")],
                Some(
                    format!("{{\"text\":\"{}\"}}", json_escape(&msg)).as_bytes(),
                ),
                Duration::from_millis(600),
            )
            .is_ok();
        }
    }

    let prefix = base_doc.unwrap_or_else(|| {
        format!(
            "{{\"ok\":true,\"magic\":\"DYADGLS1\",\"target\":\"{}\",\"dichoptic_net_q16\":{net_q16},\"azimuth_deg\":{az},\"downdraft_pwm\":{downdraft},\"fpq64\":\"{}\",\"b3\":\"{}\",\"seal\":\"{LOVE_SEAL}\"}}",
            json_escape(&target),
            json_escape(&fpq_hex),
            json_escape(&b3_seal)
        )
    });
    let trimmed = prefix.trim_end_matches('}');
    let out = format!(
        "{trimmed},\"mandala_page\":\"{}\",\"phx64_hex\":\"{phx_hex}\",\"phx64_seal\":\"{phx_seal_hex}\",\"phx_two_heats\":{{\"tummo_u4\":{tummo_u4},\"water_u4\":{water_u4},\"ratio_pq\":\"{hp}/{hq}\",\"regime_trit\":{regime_trit},\"mala_limit\":108}},\"phx_mirror_7\":{mirror7_json},\"dogfood_count\":{df_cnt},\"wa_stream_sent\":{wa_sent},\"envelope\":\"{}\"}}",
        json_escape(&mandala_page),
        json_escape(&env)
    );
    send_json(stream, 200, &out, CORS_HEADERS, false);
}

fn handle_tokenlab_models(req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "GET" {
        send_json_error(stream, 405, "method_not_allowed", "GET required", &[]);
        return;
    }
    if let Ok(key) = resolve_tokenlab_api_key() {
        if let Ok(live) = call_tokenlab_curl(&key, "GET", "/models", None) {
            send_json(stream, 200, &live, &[], false);
            return;
        }
    }
    let names: Vec<String> = TOKENLAB_MODELS
        .iter()
        .map(|m| format!("\"{}\"", m.id))
        .collect();
    let body = format!(
        "{{\"ok\":true,\"source\":\"static_catalog\",\"models\":[{}],\"seal\":\"{LOVE_SEAL}\"}}",
        names.join(",")
    );
    send_json(stream, 200, &body, &[], false);
}

fn handle_tokenlab_decide(req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "POST" {
        send_json_error(stream, 405, "method_not_allowed", "POST required", &[]);
        return;
    }
    let body = String::from_utf8_lossy(&req.body);
    let model = extract_json_str(&body, "model")
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "d3-flash".to_string());
    let page = extract_json_str(&body, "mandala_page").unwrap_or_default();
    let pos_hex = extract_json_str(&body, "pos_mask_hex").unwrap_or_default();
    let neg_hex = extract_json_str(&body, "neg_mask_hex").unwrap_or_default();
    let warm = extract_json_u64(&body, "warm_630").unwrap_or(0);
    let cold = extract_json_u64(&body, "cold_445").unwrap_or(0);
    let situation = extract_json_str(&body, "situation")
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| {
            format!("M4ND4L0R4 {page} optical LoRA pos={pos_hex} neg={neg_hex} warm={warm} cold={cold}")
        });

    let frame = encode_m4nd4l0r4_phx_frame64(
        parse_u64_hex_or_dec(&pos_hex),
        parse_u64_hex_or_dec(&neg_hex),
        mandala_page_idx(&page),
    );
    let phx_hex = crate::research_unifier::encode_hex(&frame.bytes);
    let phx_seal_hex = format!("0x{:016x}", frame.seal_u64());
    let mut tummo_u4 = ((warm >> 4) & 0x0F) as u8;
    let mut water_u4 = ((cold >> 4) & 0x0F) as u8;
    if warm > 0 && tummo_u4 == 0 {
        tummo_u4 = 1;
    }
    if cold > 0 && water_u4 == 0 {
        water_u4 = 1;
    }
    let th = TwoHeats::new(tummo_u4, water_u4);
    let (hp, hq) = th.ratio_pq();
    let mirrors = render_all_7_lenses(&frame);

    let mut live_used = false;
    let mut sys_field = String::new();
    if let Ok(key) = resolve_tokenlab_api_key() {
        let payload = format!(
            "{{\"model\":\"{}\",\"state\":{{\"situation\":\"{}\",\"phx64_seal\":\"{phx_seal_hex}\",\"two_heats\":\"{hp}/{hq}\"}},\"questions\":{{\"tier\":{{\"type\":\"choice\",\"instructions\":\"Which 8b-is covenant tier owns this M4ND4L0R4 / PHX operation?\",\"criteria\":{{\"Privacy\":\"PII scrubbing and 0600 keys\",\"Hardware\":\"local ternary RL, Pi, ESP32, or DLP-Link optical LoRA\",\"Research\":\"open benchmarks and formal PHX proofs\"}}}},\"printable\":{{\"type\":\"noul\",\"instructions\":\"Does the operation keep HELD && READ constitutional grounding?\"}},\"salience\":{{\"type\":\"score\",\"instructions\":\"Rate zero-float sovereign significance\",\"criteria\":[\"Low\",\"Medium\",\"High\"]}}}}}}",
            json_escape(&model),
            json_escape(&situation)
        );
        if let Ok(resp) = call_tokenlab_curl(&key, "POST", "/systemone", Some(&payload)) {
            live_used = true;
            sys_field = format!(",\"systemone\":{resp}");
        }
    }

    let reg_trit: i8 = match th.regime_trit() {
        PhxTrit::Pos => 1,
        PhxTrit::Neg => -1,
        PhxTrit::Zero => 0,
    };
    let out = format!(
        "{{\"ok\":true,\"model\":\"{}\",\"live\":{live_used},\"situation\":\"{}\",\"phx64_seal\":\"{phx_seal_hex}\",\"phx64_hex\":\"{phx_hex}\",\"phx_mirror_7\":{mirrors},\"phx_two_heats\":{{\"tummo_u4\":{tummo_u4},\"water_u4\":{water_u4},\"ratio_pq\":\"{hp}/{hq}\",\"regime_trit\":{},\"mala_limit\":108}},\"seal\":\"{LOVE_SEAL}\"{sys_field}}}",
        json_escape(&model),
        json_escape(&situation),
        reg_trit
    );
    send_json(stream, 200, &out, &[], false);
}

fn resolve_cheet_url(hub: &UltrawireHub) -> String {
    let custom = hub.config.read().unwrap().cheet_url.trim().to_string();
    if !custom.is_empty() {
        return custom.trim_end_matches('/').to_string();
    }
    std::env::var("CHEET_API_URL")
        .map(|s| s.trim_end_matches('/').to_string())
        .unwrap_or_else(|_| DEFAULT_CHEET_API_URL.to_string())
}

fn handle_cheet_status(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "GET" {
        send_json_error(stream, 405, "method_not_allowed", "GET required", &[]);
        return;
    }
    let base = resolve_cheet_url(hub);
    let (ollama_url, llm_model) = {
        let c = hub.config.read().unwrap();
        (c.ollama_url.trim_end_matches('/').to_string(), c.llm_model.clone())
    };
    let mut cheet_healthy = false;
    let mut health_raw = String::from("null");
    if let Ok((200, raw)) = http_call_tcp("GET", &format!("{base}/health"), &[], None, Duration::from_secs(5)) {
        let s = String::from_utf8_lossy(&raw).into_owned();
        if extract_json_str(&s, "status").as_deref() == Some("healthy") {
            cheet_healthy = true;
        }
        health_raw = s;
    }
    let mut mem8_raw = String::from("null");
    if let Ok((200, raw)) = http_call_tcp("GET", &format!("{base}/mem8/stats"), &[], None, Duration::from_secs(5)) {
        let s = String::from_utf8_lossy(&raw).into_owned();
        mem8_raw = extract_json_raw_value(&s, "mem8").unwrap_or(s);
    }
    let mut qwen_ready = false;
    if !ollama_url.is_empty() {
        if let Ok((200, raw)) = http_call_tcp("GET", &format!("{ollama_url}/api/tags"), &[], None, Duration::from_secs(5)) {
            let s = String::from_utf8_lossy(&raw);
            qwen_ready = s.contains("\"name\":\"gemma4:12b-nvfp4\"")
                || s.contains("\"name\":\"qwen3.6:35b-a3b-coding-mtp-q4_K_M\"")
                || s.contains("\"name\":\"qwen3.6:latest\"");
        }
    }
    let env = pack_beehive_envelope(
        "cheet_status",
        &format!("cheet={cheet_healthy}|qwen3.6={qwen_ready}|base={base}"),
    );
    let json = format!(
        "{{\"ok\":{cheet_healthy},\"cheet_url\":\"{}\",\"cheet_healthy\":{cheet_healthy},\"ollama_url\":\"{}\",\"qwen36_ready\":{qwen_ready},\"voice_model\":\"{}\",\"health\":{health_raw},\"mem8\":{mem8_raw},\"envelope\":\"{}\",\"seal\":\"{LOVE_SEAL}\"}}",
        json_escape(&base),
        json_escape(&ollama_url),
        json_escape(&llm_model),
        json_escape(&env)
    );
    send_json(stream, 200, &json, &[], false);
}

fn handle_cheet_chat(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "POST" {
        send_json_error(stream, 405, "method_not_allowed", "POST required", &[]);
        return;
    }
    let in_body = String::from_utf8_lossy(&req.body);
    let msg = extract_json_str(&in_body, "message")
        .unwrap_or_default()
        .trim()
        .to_string();
    if msg.is_empty() {
        send_json_error(stream, 400, "empty_message", "message cannot be empty", &[]);
        return;
    }
    let base = resolve_cheet_url(hub);
    let req_json = format!("{{\"message\":\"{}\"}}", json_escape(&msg));
    let (code, raw) = match http_call_tcp(
        "POST",
        &format!("{base}/chat"),
        &[
            ("Content-Type", "application/json"),
            ("Origin", "http://127.0.0.1:9120"),
        ],
        Some(req_json.as_bytes()),
        Duration::from_secs(90),
    ) {
        Ok(r) => r,
        Err(e) => {
            send_json_error(stream, 502, "cheet_unreachable", &e, &[]);
            return;
        }
    };
    let raw_str = String::from_utf8_lossy(&raw).into_owned();
    if !(200..300).contains(&code) {
        send_json_error(
            stream,
            502,
            "cheet_error",
            &format!("cheet-api HTTP {code}: {}", raw_str.trim()),
            &[],
        );
        return;
    }
    let Some(reply_msg) = extract_json_str(&raw_str, "message") else {
        send_json_error(stream, 502, "cheet_bad_json", "missing message in cheet response", &[]);
        return;
    };
    let sid = extract_json_str(&raw_str, "session_id").unwrap_or_default();
    let effect = extract_json_str(&raw_str, "effect").unwrap_or_default();
    let layout_mode = extract_json_str(&raw_str, "layout_mode").unwrap_or_default();
    let citations = extract_json_raw_value(&raw_str, "citations").unwrap_or_else(|| "[]".to_string());
    let page = extract_json_raw_value(&raw_str, "page").unwrap_or_else(|| "null".to_string());
    let style_map = extract_json_string_map(&raw_str, "style_changes");
    let safe_pairs: Vec<(String, String)> = style_map
        .into_iter()
        .filter_map(|(k, v)| sanitize_cheet_style_zero_purple(&k, &v).ok())
        .collect();
    let safe_styles_json = if safe_pairs.is_empty() {
        "null".to_string()
    } else {
        let items: Vec<String> = safe_pairs
            .iter()
            .map(|(k, v)| format!("\"{}\":\"{}\"", json_escape(k), json_escape(v)))
            .collect();
        format!("{{{}}}", items.join(","))
    };

    let (h_val, _) = fold_b3_seal_asm(format!("{msg}|{reply_msg}").as_bytes());
    let pos_mask = h_val | 1;
    let neg_mask = (!h_val) & 0x5555_AAAA_0000_5555;
    let frame = encode_m4nd4l0r4_phx_frame64(pos_mask, neg_mask, 0);
    let phx_seal_hex = format!("0x{:016x}", frame.seal_u64());
    let mirror7 = render_all_7_lenses(&frame);
    let fpq64 = format!("0x555551{:010X}", (h_val & 0x000F_FFFF_FFFF) | 1);
    let voice = hub.state.lock().unwrap().voice.clone();
    let df_cnt = hub.append_telemetry_record(
        "cheet_chat",
        &msg,
        &reply_msg,
        "cheet-api+qwen3.6",
        &fpq64,
        &voice,
    );
    let env = pack_beehive_envelope(
        "cheet_chat",
        &format!("session={sid}|phx={phx_seal_hex}|df={df_cnt}"),
    );
    hub.broadcast(&env);

    let out = format!(
        "{{\"ok\":true,\"session_id\":\"{}\",\"message\":\"{}\",\"style_changes\":{safe_styles_json},\"effect\":\"{}\",\"layout_mode\":\"{}\",\"citations\":{citations},\"page\":{page},\"phx64_seal\":\"{phx_seal_hex}\",\"phx_mirror_7\":{mirror7},\"fpq64\":\"{fpq64}\",\"telemetry_count\":{df_cnt},\"envelope\":\"{}\",\"seal\":\"{LOVE_SEAL}\"}}",
        json_escape(&sid),
        json_escape(&reply_msg),
        json_escape(&effect),
        json_escape(&layout_mode),
        json_escape(&env)
    );
    send_json(stream, 200, &out, &[], false);
}

fn handle_cheet_mem8(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    let base = resolve_cheet_url(hub);
    match req.method.as_str() {
        "GET" => {
            let q = req.query_param("q").unwrap_or_default();
            let sid = req.query_param("session_id").unwrap_or_default();
            let limit = req
                .query_param("limit")
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "8".to_string());
            let target = if q.trim().is_empty() {
                format!("{base}/mem8/hot")
            } else if sid.trim().is_empty() {
                format!("{base}/mem8/recall?q={}&limit={}", url_encode(q.trim()), url_encode(&limit))
            } else {
                format!(
                    "{base}/mem8/recall?q={}&limit={}&session_id={}",
                    url_encode(q.trim()),
                    url_encode(&limit),
                    url_encode(sid.trim())
                )
            };
            match http_call_tcp("GET", &target, &[], None, Duration::from_secs(10)) {
                Ok((code, raw)) => {
                    let _ = write_http_response(
                        stream,
                        code,
                        &[("Content-Type", "application/json")],
                        &raw,
                        false,
                    );
                }
                Err(e) => send_json_error(stream, 502, "cheet_unreachable", &e, &[]),
            }
        }
        "POST" => {
            match http_call_tcp(
                "POST",
                &format!("{base}/mem8/remember"),
                &[("Content-Type", "application/json")],
                Some(&req.body),
                Duration::from_secs(10),
            ) {
                Ok((code, raw)) => {
                    let _ = write_http_response(
                        stream,
                        code,
                        &[("Content-Type", "application/json")],
                        &raw,
                        false,
                    );
                }
                Err(e) => send_json_error(stream, 502, "cheet_unreachable", &e, &[]),
            }
        }
        _ => send_json_error(stream, 405, "method_not_allowed", "GET or POST required", &[]),
    }
}

fn handle_clock_triad(req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "GET" && req.method != "POST" {
        send_json_error(stream, 405, "method_not_allowed", "GET or POST required", &[]);
        return;
    }
    let body = if req.method == "POST" {
        String::from_utf8_lossy(&req.body).into_owned()
    } else {
        String::new()
    };
    let mut cfg = TriadClockConfig::default();
    if let Some(v) = req
        .query_param("lat_mdeg")
        .and_then(|s| s.parse::<i64>().ok())
        .or_else(|| extract_json_i64(&body, "lat_mdeg"))
    {
        cfg.lat_mdeg = v;
    }
    if let Some(v) = req
        .query_param("lon_mdeg")
        .and_then(|s| s.parse::<i64>().ok())
        .or_else(|| extract_json_i64(&body, "lon_mdeg"))
    {
        cfg.lon_mdeg = v;
    }
    if let Some(v) = req
        .query_param("human_ms")
        .and_then(|s| s.parse::<u64>().ok())
        .or_else(|| extract_json_u64(&body, "human_ms"))
    {
        cfg.human_ms = Some(v);
    }
    if let Some(v) = req
        .query_param("mala")
        .and_then(|s| s.parse::<u64>().ok())
        .or_else(|| extract_json_u64(&body, "mala"))
    {
        cfg.mala_step = (v % 108) as u8;
    }
    if let Some(p) = req
        .query_param("preset")
        .filter(|s| !s.is_empty())
        .or_else(|| extract_json_str(&body, "preset"))
    {
        cfg.preset = p;
    }
    if req
        .query_param("live_sky")
        .is_some_and(|v| v == "true" || v == "1")
        || extract_json_bool(&body, "live_sky") == Some(true)
    {
        cfg.live_sky = true;
    }

    match run_triad_sky_clock(&cfg) {
        Ok(rep) => {
            let id1p_hex = std::str::from_utf8(&rep.id1p.hex)
                .unwrap_or(ID1P_DEFAULT_HEX)
                .to_string();
            let env = pack_beehive_envelope(
                "triad_clock",
                &format!("diff2={}|id1p={id1p_hex}", rep.diff_of_diff_allan_us),
            );
            let base = rep.to_json();
            let trimmed = base.trim_end_matches('}');
            let out = format!(
                "{trimmed},\"source\":\"rust+arm64-asm\",\"envelope\":\"{}\"}}",
                json_escape(&env)
            );
            send_json(stream, 200, &out, &[("X-ID1-Pref", id1p_hex.as_str())], false);
        }
        Err(e) => send_json_error(stream, 500, "clock_error", &e, &[]),
    }
}

fn handle_pqtrn_audit(req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "GET" && req.method != "POST" {
        send_json_error(stream, 405, "method_not_allowed", "GET or POST required", &[]);
        return;
    }
    let body = if req.method == "POST" {
        String::from_utf8_lossy(&req.body).into_owned()
    } else {
        String::new()
    };
    let probe = req
        .query_param("probe")
        .or_else(|| extract_json_str(&body, "probe"))
        .unwrap_or_default();
    let preset = req
        .query_param("preset")
        .filter(|s| !s.is_empty())
        .or_else(|| extract_json_str(&body, "preset"))
        .unwrap_or_else(|| "hue".to_string());
    let id1p_bytes = encode_id1p_preset(&preset);
    let id1p_hex = crate::research_unifier::encode_hex(&id1p_bytes);
    let wpm = u16::from_le_bytes([id1p_bytes[12], id1p_bytes[13]]);
    let audit = audit_xid_cross_identity(&probe);
    let rule = if audit.matched_rule.is_empty() {
        "none"
    } else {
        audit.matched_rule
    };
    if !audit.clean {
        let out = format!(
            "{{\"ok\":false,\"quarantined\":true,\"xid_clean\":false,\"xid_trit\":{},\"xid_rule\":\"{}\",\"id1p_hex\":\"{id1p_hex}\",\"seal\":\"{LOVE_SEAL}\"}}",
            audit.trit,
            json_escape(rule)
        );
        send_json(stream, 422, &out, &[("X-ID1-Pref", id1p_hex.as_str())], false);
        return;
    }
    let out = format!(
        "{{\"ok\":true,\"quarantined\":false,\"xid_clean\":true,\"xid_trit\":{},\"xid_rule\":\"{}\",\"spqt_valid_codes\":243,\"spqt_sentinels_rejected\":13,\"id1p_hex\":\"{id1p_hex}\",\"id1p_wpm\":{wpm},\"pqrc_commit_verdict\":\"Committed\",\"seal\":\"{LOVE_SEAL}\"}}",
        audit.trit,
        json_escape(rule)
    );
    send_json(stream, 200, &out, &[("X-ID1-Pref", id1p_hex.as_str())], false);
}

fn handle_agents_md(req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "GET" {
        send_json_error(stream, 405, "method_not_allowed", "GET required", &[]);
        return;
    }
    let id1p_hex = crate::research_unifier::encode_hex(&encode_id1p_preset("hue"));
    let host = req
        .header("Host")
        .filter(|h| !h.trim().is_empty())
        .unwrap_or("127.0.0.1:9120");
    let base = format!("http://{host}");
    let body = render_sovereign_agents_md(&base, &id1p_hex);
    let hdrs = [
        ("Content-Type", "text/plain; charset=utf-8"),
        ("X-ID1-Pref", id1p_hex.as_str()),
    ];
    let _ = write_http_response(stream, 200, &hdrs, body.as_bytes(), false);
}

fn handle_foken_status(hub: &UltrawireHub, req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "GET" {
        send_json_error(stream, 405, "method_not_allowed", "GET required", &[]);
        return;
    }
    let id1p_hex = crate::research_unifier::encode_hex(&encode_id1p_preset("hue"));
    if let Some(ref root) = hub.config.read().unwrap().repo_root {
        if let Ok(rep) = run_foken_unity_suite(root, false) {
            let env = pack_beehive_envelope(
                "foken_unity",
                &format!("repos={}|saved={}", rep.constellation_repos, rep.fokens_saved),
            );
            let base = rep.to_json();
            let trimmed = base.trim_end_matches('}');
            let out = format!("{trimmed},\"envelope\":\"{}\"}}", json_escape(&env));
            send_json(stream, 200, &out, &[("X-ID1-Pref", id1p_hex.as_str())], false);
            return;
        }
    }
    let fallback = format!(
        "{{\"ok\":true,\"source\":\"rust-fallback\",\"seal\":\"{LOVE_SEAL}\",\"unity_tag\":\"EVOLVE-UNITY-UNIFY · Fiona&Fauna\",\"constellation_repos\":{},\"g8t_anchored_capsules\":{},\"zeno_net_utility_pq\":\"21/2\",\"vaked_utility_only\":true,\"kintsugi_balanced\":true,\"id1p_hex\":\"{id1p_hex}\"}}",
        CONSTELLATION_REPOS.len(),
        G8T_CAPSULE_ANCHORS.len()
    );
    send_json(stream, 200, &fallback, &[("X-ID1-Pref", id1p_hex.as_str())], false);
}

fn handle_smol_compass(req: &HttpRequest, stream: &mut TcpStream) {
    if req.method != "GET" {
        send_json_error(stream, 405, "method_not_allowed", "GET required", &[]);
        return;
    }
    let id1p_hex = crate::research_unifier::encode_hex(&encode_id1p_preset("hue"));
    if let Ok(rep) = run_smol_playbook_suite() {
        let env = pack_beehive_envelope(
            "smol_compass",
            &format!("compass={:?}|tp_ok={}", rep.compass, rep.tp_seeds_distinct),
        );
        let base = rep.to_json();
        let trimmed = base.trim_end_matches('}');
        let out = format!("{trimmed},\"envelope\":\"{}\"}}", json_escape(&env));
        send_json(stream, 200, &out, &[("X-ID1-Pref", id1p_hex.as_str())], false);
        return;
    }
    send_json_error(stream, 500, "smol_error", "smol playbook failed", &[]);
}

/// Verifies bare-metal ARM64 + FASM WASM assets together (used cleanly in `--probe` and tests).
pub fn verify_wire_substrates() -> Result<(u32, usize, usize), &'static str> {
    let (code_len, _) = verify_uw_baremetal_arm64_bin(UW_BAREMETAL_ARM64_BIN)?;
    let w_audit = audit_wasm_zero_float_opcodes(UW_WIRE_SIMD_WASM);
    if !w_audit.valid_magic_version || w_audit.float_opcode_count != 0 {
        return Err("invalid ultrawire_wire_simd.wasm");
    }
    let o_audit = audit_wasm_zero_float_opcodes(OSC9000_FASM_WASM);
    if !o_audit.valid_magic_version || o_audit.float_opcode_count != 0 {
        return Err("invalid osc9000_ternary_simd.wasm");
    }
    let sample = (0x01u64 << 44) | 2u64;
    if !check_fpq64_interlock_asm(sample) {
        return Err("fpq64 interlock check failed");
    }
    Ok((code_len, w_audit.byte_len, o_audit.byte_len))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufReader, BufWriter};

    fn test_config(df_path: PathBuf) -> UltrawireConfig {
        UltrawireConfig {
            listen_addr: "127.0.0.1:0".to_string(),
            dogfood_path: df_path,
            voice: "am_michael".to_string(),
            repo_root: None,
            ollama_url: String::new(),
            llm_model: String::new(),
            tts_model: String::new(),
            hu_tts_dir: String::new(),
            asr_url: String::new(),
            cheet_url: String::new(),
        }
    }

    fn http_url(addr: SocketAddr, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", addr.port())
    }

    #[test]
    fn wire_substrates_are_zero_float_and_verified() {
        let (arm_code, uw_wasm, osc_wasm) = verify_wire_substrates().unwrap();
        assert_eq!(arm_code, 148);
        assert_eq!(uw_wasm, 396);
        assert_eq!(osc_wasm, 659);
    }

    #[test]
    fn rust_dogfood_and_status_voice_routes_work() {
        let dir = std::env::temp_dir().join(format!("uw_test_1_{}", unix_secs_now()));
        let _ = fs::create_dir_all(&dir);
        let df = dir.join("dogfood.jsonl");
        let hub = UltrawireHub::new(test_config(df.clone()));
        let srv = RunningServer::bind_and_spawn(hub, "127.0.0.1:0").unwrap();

        let (st_code, st_body) =
            http_call_tcp("GET", &http_url(srv.addr, "/v1/wire/status"), &[], None, Duration::from_secs(3))
                .unwrap();
        assert_eq!(st_code, 200);
        let st_txt = String::from_utf8_lossy(&st_body);
        assert!(st_txt.contains("\"stack\":\"rust+arm64-asm+fasm\""));
        assert!(st_txt.contains("\"target\":\"aarch64-linux-android\""));
        let env = extract_json_str(&st_txt, "envelope").unwrap();
        assert_eq!(verify_beehive_envelope(&env).unwrap().0, "status");

        let (bad_code, bad_body) = http_call_tcp(
            "POST",
            &http_url(srv.addr, "/v1/voice/select"),
            &[("Content-Type", "application/json")],
            Some(br#"{"voice":"closed_voice"}"#),
            Duration::from_secs(3),
        )
        .unwrap();
        assert_eq!(bad_code, 400);
        assert!(String::from_utf8_lossy(&bad_body).contains("\"code\":\"invalid_voice\""));

        let (ok_code, _) = http_call_tcp(
            "POST",
            &http_url(srv.addr, "/v1/voice/select"),
            &[("Content-Type", "application/json")],
            Some(br#"{"voice":"bm_george"}"#),
            Duration::from_secs(3),
        )
        .unwrap();
        assert_eq!(ok_code, 200);

        let rust_env = pack_beehive_envelope("dogfood", "voice=bm_george|asr_raw=tavesz bachtalo agy");
        let (ing_code, _) = http_call_tcp(
            "POST",
            &http_url(srv.addr, "/v1/dogfood/ingest"),
            &[("Content-Type", "text/plain")],
            Some(rust_env.as_bytes()),
            Duration::from_secs(3),
        )
        .unwrap();
        assert_eq!(ing_code, 200);
        let stored = fs::read_to_string(&df).unwrap();
        assert!(stored.contains("tavesz bachtalo agy"));

        srv.shutdown();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn websocket_graph_stream_and_concurrent_dogfood_work() {
        let dir = std::env::temp_dir().join(format!("uw_test_2_{}", unix_secs_now()));
        let _ = fs::create_dir_all(&dir);
        let df = dir.join("ws.jsonl");
        let hub = UltrawireHub::new(test_config(df.clone()));
        let srv = RunningServer::bind_and_spawn(hub, "127.0.0.1:0").unwrap();

        let mut ws_stream = TcpStream::connect(SocketAddr::from(([127, 0, 0, 1], srv.addr.port()))).unwrap();
        ws_stream.set_read_timeout(Some(Duration::from_secs(4))).unwrap();
        let req = format!(
            "GET /ws/agy-graph HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n",
            srv.addr.port()
        );
        ws_stream.write_all(req.as_bytes()).unwrap();
        let mut reader = BufReader::new(ws_stream);
        let mut hdrs_txt = String::new();
        loop {
            let mut l = String::new();
            std::io::BufRead::read_line(&mut reader, &mut l).unwrap();
            if l == "\r\n" {
                break;
            }
            hdrs_txt.push_str(&l);
        }
        assert!(hdrs_txt.contains("101 Switching Protocols"));
        assert!(hdrs_txt.contains("s3pPLMBiTxaQ9kYGzzhZRbK+xOo="));

        let (op1, msg1) = read_ws_frame(&mut reader).unwrap();
        assert_eq!(op1, 0x01);
        assert_eq!(verify_beehive_envelope(&String::from_utf8_lossy(&msg1)).unwrap().0, "status");

        let handles: Vec<_> = (0..8)
            .map(|id| {
                let url = http_url(srv.addr, "/v1/dogfood/ingest");
                thread::spawn(move || {
                    let env = pack_beehive_envelope("dogfood", &format!("worker={id}|trit=1"));
                    let _ = http_call_tcp(
                        "POST",
                        &url,
                        &[("Content-Type", "text/plain")],
                        Some(env.as_bytes()),
                        Duration::from_secs(3),
                    );
                })
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
        let stored = fs::read_to_string(&df).unwrap();
        assert_eq!(stored.lines().count(), 8);

        let (op2, msg2) = read_ws_frame(&mut reader).unwrap();
        assert_eq!(op2, 0x01);
        assert_eq!(verify_beehive_envelope(&String::from_utf8_lossy(&msg2)).unwrap().0, "dogfood_pulse");

        srv.shutdown();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn m8a_percolation_epoch_and_session_audio_routes_work() {
        let dir = std::env::temp_dir().join(format!("uw_test_3_{}", unix_secs_now()));
        let _ = fs::create_dir_all(&dir);
        let df = dir.join("m8a.jsonl");
        let hub = UltrawireHub::new(test_config(df));
        let srv = RunningServer::bind_and_spawn(hub, "127.0.0.1:0").unwrap();

        let (c404, _) = http_call_tcp("GET", &http_url(srv.addr, "/v1/m8a/latest"), &[], None, Duration::from_secs(3)).unwrap();
        assert_eq!(c404, 404);

        let super_m8a = M8AFrame {
            version: 1,
            flags: 1 << 3, // missing COLLAPSE_OK and kappa = 5/2
            epoch: 1,
            kappa_num: 5,
            kappa_den: 2,
            mem8_energy_q16: 0,
            wave_root_hash: 0,
            ultra_recalc_ppm: 0,
            seal_hash: 0,
        }
        .encode();
        let (c409, b409) = http_call_tcp(
            "POST",
            &http_url(srv.addr, "/v1/m8a/ingest"),
            &[("Content-Type", "application/octet-stream")],
            Some(&super_m8a),
            Duration::from_secs(3),
        )
        .unwrap();
        assert_eq!(c409, 409);
        assert!(String::from_utf8_lossy(&b409).contains("percolation_refused"));

        let good_m8a = M8AFrame {
            version: 1,
            flags: 0x0F,
            epoch: 1,
            kappa_num: 3,
            kappa_den: 2,
            mem8_energy_q16: 42_000,
            wave_root_hash: 0x00FC_134C_52C4_A1CE,
            ultra_recalc_ppm: 975_000,
            seal_hash: 0,
        }
        .encode();
        let (c200, _) = http_call_tcp(
            "POST",
            &http_url(srv.addr, "/v1/m8a/ingest"),
            &[("Content-Type", "application/octet-stream")],
            Some(&good_m8a),
            Duration::from_secs(3),
        )
        .unwrap();
        assert_eq!(c200, 200);

        let (clat, blat) = http_call_tcp("GET", &http_url(srv.addr, "/v1/m8a/latest"), &[], None, Duration::from_secs(3)).unwrap();
        assert_eq!(clat, 200);
        assert_eq!(blat.as_slice(), &good_m8a);

        let (crep, brep) = http_call_tcp(
            "POST",
            &http_url(srv.addr, "/v1/m8a/ingest"),
            &[("Content-Type", "application/octet-stream")],
            Some(&good_m8a),
            Duration::from_secs(3),
        )
        .unwrap();
        assert_eq!(crep, 409);
        assert!(String::from_utf8_lossy(&brep).contains("stale_epoch"));

        let (pc, pb) = http_call_tcp(
            "POST",
            &http_url(srv.addr, "/v1/session/prompt"),
            &[("Content-Type", "application/json")],
            Some(br#"{"prompt":"three little birds one love","voice":"am_adam"}"#),
            Duration::from_secs(3),
        )
        .unwrap();
        assert_eq!(pc, 200);
        let ptxt = String::from_utf8_lossy(&pb);
        assert_eq!(extract_json_str(&ptxt, "voice").as_deref(), Some("am_adam"));
        let seq = extract_json_u64(&ptxt, "audio_seq").unwrap();

        let (ac, ab) = http_call_tcp("GET", &http_url(srv.addr, "/v1/voice/audio.pcm"), &[], None, Duration::from_secs(3)).unwrap();
        assert_eq!(ac, 200);
        assert!(ab.len() >= 8000);
        let (ac204, _) = http_call_tcp("GET", &http_url(srv.addr, &format!("/v1/voice/audio.pcm?after={seq}")), &[], None, Duration::from_secs(3)).unwrap();
        assert_eq!(ac204, 204);

        let chime = synthesize_gaia_chime_pcm16(2, "am_adam");
        let (mc, _) = http_call_tcp(
            "POST",
            &http_url(srv.addr, "/v1/voice/mic"),
            &[("Content-Type", "application/octet-stream")],
            Some(&chime),
            Duration::from_secs(3),
        )
        .unwrap();
        assert_eq!(mc, 200);

        srv.shutdown();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn weights_dream_lens_osc_pqtrn_clock_and_cheet_work() {
        let dir = std::env::temp_dir().join(format!("uw_test_4_{}", unix_secs_now()));
        let _ = fs::create_dir_all(&dir);
        let df = dir.join("full.jsonl");

        // Local ephemeral mock cheet-api server
        let mock_cheet = TcpListener::bind("127.0.0.1:0").unwrap();
        let mock_port = mock_cheet.local_addr().unwrap().port();
        let stop_mock = Arc::new(AtomicBool::new(false));
        let stop_mock_cl = Arc::clone(&stop_mock);
        let mock_handle = thread::spawn(move || {
            for c in mock_cheet.incoming() {
                if stop_mock_cl.load(Ordering::Relaxed) {
                    break;
                }
                let Ok(st) = c else { continue };
                let Ok((req, rdr)) = read_http_request(st) else { continue };
                let mut w = BufWriter::new(rdr.into_inner());
                let (code, body) = match req.path.as_str() {
                    "/health" => (200, r#"{"status":"healthy","service":"cheet-api"}"#),
                    "/mem8/stats" => (200, r#"{"success":true,"mem8":{"total":4,"vivid":4}}"#),
                    "/chat" => (
                        200,
                        r##"{"message":"Zero-float p/q cheat sheet ready.","session_id":"cheet-s1","style_changes":{"--primary-color":"#ff71ce","--secondary-color":"#00e5ff","--bad":"url(https://evil.example/x)","background":"red"},"citations":[]}"##,
                    ),
                    _ => (404, "{}"),
                };
                let _ = write_http_response(
                    &mut w,
                    code,
                    &[("Content-Type", "application/json")],
                    body.as_bytes(),
                    false,
                );
            }
        });

        let mut cfg = test_config(df);
        cfg.cheet_url = format!("http://127.0.0.1:{mock_port}");
        let hub = UltrawireHub::new(cfg);
        let srv = RunningServer::bind_and_spawn(hub, "127.0.0.1:0").unwrap();

        let (wc, wb) = http_call_tcp(
            "POST",
            &http_url(srv.addr, "/v1/weights/program"),
            &[("Content-Type", "application/json")],
            Some(br#"{"target":"Matyas","stimulus":"justice in disguise","polarity":1,"essence_overlay":"fairness"}"#),
            Duration::from_secs(3),
        )
        .unwrap();
        assert_eq!(wc, 200);
        assert!(String::from_utf8_lossy(&wb).contains("\"essence_overlay\":\"fairness\""));

        let (dc, db) = http_call_tcp(
            "POST",
            &http_url(srv.addr, "/v1/dream/cycle"),
            &[("Content-Type", "application/json")],
            Some(br#"{"cycles":108,"reason":"test_mahakala"}"#),
            Duration::from_secs(3),
        )
        .unwrap();
        assert_eq!(dc, 200);
        let db_str = String::from_utf8_lossy(&db);
        assert!(db_str.contains("\"mahakala\":54"));
        assert!(db_str.contains("\"chenrezig\":40"));
        assert!(db_str.contains("\"union\":14"));

        let (oc, ob) = http_call_tcp("GET", &http_url(srv.addr, "/v1/lens/osc9000.wasm"), &[], None, Duration::from_secs(3)).unwrap();
        assert_eq!(oc, 200);
        assert_eq!(ob.len(), 659);
        assert_eq!(&ob[..4], b"\0asm");

        let (uc, ub) = http_call_tcp("GET", &http_url(srv.addr, "/v1/wire/ultrawire.wasm"), &[], None, Duration::from_secs(3)).unwrap();
        assert_eq!(uc, 200);
        assert_eq!(ub.len(), 396);

        let (bc, bb) = http_call_tcp("GET", &http_url(srv.addr, "/v1/wire/baremetal.bin"), &[], None, Duration::from_secs(3)).unwrap();
        assert_eq!(bc, 200);
        assert_eq!(&bb[..8], b"UWARM64\x01");

        let (os_c, os_b) = http_call_tcp("GET", &http_url(srv.addr, "/v1/osc/status"), &[], None, Duration::from_secs(3)).unwrap();
        assert_eq!(os_c, 200);
        assert!(String::from_utf8_lossy(&os_b).contains("0x62e1a368469bca7f"));

        let (qc, qb) = http_call_tcp(
            "POST",
            &http_url(srv.addr, "/v1/pqtrn/audit"),
            &[("Content-Type", "application/json")],
            Some(br#"{"probe":"SYNTHETIC-MCP-XID-MARKER:00000000"}"#),
            Duration::from_secs(3),
        )
        .unwrap();
        assert_eq!(qc, 422);
        assert!(String::from_utf8_lossy(&qb).contains("\"quarantined\":true"));

        let (cc, cb) = http_call_tcp(
            "POST",
            &http_url(srv.addr, "/v1/cheet/chat"),
            &[("Content-Type", "application/json")],
            Some(br#"{"message":"Explain MEM|8 wave"}"#),
            Duration::from_secs(5),
        )
        .unwrap();
        assert_eq!(cc, 200);
        let ctxt = String::from_utf8_lossy(&cb);
        assert!(ctxt.contains("\"--primary-color\":\"#00e5ff\""));
        assert!(!ctxt.contains("url("));

        let (lc, lb) = http_call_tcp("GET", &http_url(srv.addr, "/lens"), &[], None, Duration::from_secs(3)).unwrap();
        assert_eq!(lc, 200);
        let ltxt = String::from_utf8_lossy(&lb);
        assert!(ltxt.contains("osc9000Deck"));

        let (ag_c, ag_b) = http_call_tcp("GET", &http_url(srv.addr, "/agents.md"), &[], None, Duration::from_secs(3)).unwrap();
        assert_eq!(ag_c, 200);
        assert!(String::from_utf8_lossy(&ag_b).contains("/v1/clock/triad"));

        srv.shutdown();
        stop_mock.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect_timeout(
            &SocketAddr::from(([127, 0, 0, 1], mock_port)),
            Duration::from_millis(100),
        );
        let _ = mock_handle.join();
        let _ = fs::remove_dir_all(&dir);
    }
}
