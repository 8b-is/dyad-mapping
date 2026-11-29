#![deny(clippy::float_arithmetic)]

//! Zero-float integer audio synthesis/resampling, RIFF WAV codec (including bitwise IEEE-754
//! `f32` PCM decode with `FP_OPS = 0`), Hungarian Piper/Phonon helpers, and HomePod sentinel
//! classification for pure-Rust `ultrawire`.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::ultrawire_codec::{http_call_tcp, json_escape};
use crate::ultra_wire::LOVE_SEAL;

pub const HOMEPOD_DEVICE_NAME: &str = "Living Room";
pub const HOMEPOD_MODEL: &str = "AudioAccessory5,1";
pub const HOMEPOD_DEFAULT_HOST: &str = "172.16.47.31";
pub const HOMEPOD_LOCAL_HOST: &str = "Living-Room.local";
pub const HOMEPOD_MAC: &str = "DA:0E:08:0E:9E:0A";
pub const HOMEPOD_AIRPLAY_PORT: u16 = 7000;
pub const HOMEPOD_HAP_PORT: u16 = 60163;
pub const DEFAULT_FFMPEG_BIN: &str =
    "/Users/peterlodri/.hermes/tools/ffmpeg-9.0.1-darwin-arm64/ffmpeg";
pub const ENV_EAR_LOG_REL_PATH: &str = ".ultramesh-mem/environment-ear.jsonl";

pub const LISTENER_MODE_SENTINEL: &str = "sentinel";
pub const LISTENER_MODE_INTERACTIVE: &str = "interactive";
pub const LISTENER_MODE_FOCUS_SILENT: &str = "focus_silent";

/// Returns `true` iff `voice` is one of the 4 allowed male `kokoro-tiny` presets.
#[must_use]
pub fn is_allowed_male_voice(voice: &str) -> bool {
    matches!(
        voice.trim(),
        "am_michael" | "am_adam" | "bm_george" | "bm_lewis"
    )
}

#[must_use]
pub fn phonon_voice_for_preset(preset: &str) -> &'static str {
    match preset {
        "am_adam" => "Alfie",
        "bm_george" => "Hugh",
        "bm_lewis" => "Russell",
        _ => "Edwin",
    }
}

/// Synthesizes a 0.90 s `24 kHz` mono PCM16 "Three Little Birds" triad chime (`FP_OPS = 0`).
#[must_use]
pub fn synthesize_gaia_chime_pcm16(seed: u64, voice: &str) -> Vec<u8> {
    const SAMPLE_RATE: usize = 24_000;
    const TOTAL_SAMPLES: usize = 21_600;
    const BASE_FREQS: [i32; 4] = [262, 330, 392, 523];
    let mut pitch_shift = match voice {
        "am_adam" => -16,
        "bm_george" => -28,
        "bm_lewis" => 18,
        _ => 0,
    };
    if (seed & 1) == 1 {
        pitch_shift += 6;
    }

    let mut pcm = Vec::with_capacity(TOTAL_SAMPLES * 2);
    let mut phase = 0usize;
    let note_len = TOTAL_SAMPLES / 4;
    for i in 0..TOTAL_SAMPLES {
        let note_idx = (i / note_len).min(3);
        let freq = (BASE_FREQS[note_idx] + pitch_shift).max(110) as usize;
        let local = i % note_len;
        let env = if local < 600 {
            (local * 4096) / 600
        } else if note_len - local < 1200 {
            ((note_len - local) * 4096) / 1200
        } else {
            4096
        };
        let step = (freq * 65_536) / SAMPLE_RATE;
        phase = (phase + step) & 0xFFFF;
        let tri = if phase < 32_768 {
            (phase as i32) - 16_384
        } else {
            49_152 - (phase as i32)
        };
        let sample = ((tri * (env as i32)) >> 14) as i16;
        pcm.extend_from_slice(&sample.to_le_bytes());
    }
    pcm
}

/// Decodes IEEE-754 binary32 bits to signed 16-bit PCM (`[-32768, 32767]`) using pure integer math.
#[must_use]
pub const fn ieee754_f32_bits_to_pcm16_int(bits: u32) -> i16 {
    let sign = (bits >> 31) != 0;
    let exp_raw = ((bits >> 23) & 0xFF) as i32;
    let frac = bits & 0x7F_FFFF;
    if exp_raw == 0 || exp_raw == 255 {
        return 0; // +/-0, subnormal, Inf, NaN
    }
    let exp = exp_raw - 127;
    if exp < -15 {
        return 0;
    }
    if exp >= 0 {
        return if sign { -32_768 } else { 32_767 };
    }
    // Magnitude in 24-bit Q23; scale by 32767 with integer shift.
    let sig = (1u64 << 23) | (frac as u64);
    let shift = 23 + (-exp);
    let mag = if shift >= 64 {
        0
    } else {
        ((sig * 32_767) >> (shift as u32)) as i32
    };
    let clamped = if mag > 32_767 { 32_767 } else { mag };
    if sign {
        -(clamped as i16)
    } else {
        clamped as i16
    }
}

/// Extracts mono PCM16 bytes and integer sample rate from a RIFF WAV buffer (`audioFmt` 1 or 3).
#[must_use]
pub fn extract_wav_pcm16_and_rate(wav: &[u8]) -> (Vec<u8>, usize) {
    if wav.len() < 44 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return (Vec::new(), 0);
    }
    let mut pos = 12usize;
    let mut audio_fmt = 1u16;
    let mut n_ch = 1u16;
    let mut sample_rate = 24_000usize;
    let mut bps = 16u16;
    let mut data_chunk: &[u8] = &[];

    while pos + 8 <= wav.len() {
        let id = &wav[pos..pos + 4];
        let raw_sz = u32::from_le_bytes([wav[pos + 4], wav[pos + 5], wav[pos + 6], wav[pos + 7]]);
        let data_start = pos + 8;
        let sz = if raw_sz == 0xFFFF_FFFF || raw_sz == 0 || data_start + (raw_sz as usize) > wav.len()
        {
            wav.len() - data_start
        } else {
            raw_sz as usize
        };
        let chunk = &wav[data_start..data_start + sz];
        if id == b"fmt " && chunk.len() >= 16 {
            audio_fmt = u16::from_le_bytes([chunk[0], chunk[1]]);
            n_ch = u16::from_le_bytes([chunk[2], chunk[3]]);
            sample_rate = u32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]) as usize;
            bps = u16::from_le_bytes([chunk[14], chunk[15]]);
        } else if id == b"data" {
            const MAX_RAW_BYTES: usize = 1_920_000;
            data_chunk = &chunk[..chunk.len().min(MAX_RAW_BYTES)];
            if raw_sz == 0xFFFF_FFFF {
                break;
            }
        }
        pos = data_start + sz + (sz & 1);
    }

    if data_chunk.is_empty() || n_ch == 0 {
        return (Vec::new(), 0);
    }
    if sample_rate == 0 {
        sample_rate = 24_000;
    }

    let ch = usize::from(n_ch);
    let mut out = Vec::new();
    if audio_fmt == 1 && bps == 16 {
        let frame_bytes = ch * 2;
        let frames = data_chunk.len() / frame_bytes;
        out.reserve(frames * 2);
        for f in 0..frames {
            let mut acc = 0i32;
            for c in 0..ch {
                let off = f * frame_bytes + c * 2;
                acc += i32::from(i16::from_le_bytes([data_chunk[off], data_chunk[off + 1]]));
            }
            let sample = (acc / (ch as i32)) as i16;
            out.extend_from_slice(&sample.to_le_bytes());
        }
    } else if audio_fmt == 3 && bps == 32 {
        let frame_bytes = ch * 4;
        let frames = data_chunk.len() / frame_bytes;
        out.reserve(frames * 2);
        for f in 0..frames {
            let mut acc = 0i32;
            for c in 0..ch {
                let off = f * frame_bytes + c * 4;
                let bits = u32::from_le_bytes([
                    data_chunk[off],
                    data_chunk[off + 1],
                    data_chunk[off + 2],
                    data_chunk[off + 3],
                ]);
                acc += i32::from(ieee754_f32_bits_to_pcm16_int(bits));
            }
            let sample = (acc / (ch as i32)).clamp(-32_768, 32_767) as i16;
            out.extend_from_slice(&sample.to_le_bytes());
        }
    } else {
        return (Vec::new(), 0);
    }
    (out, sample_rate)
}

#[must_use]
pub fn resample_pcm16_mono(pcm: &[u8], src_rate: usize, dst_rate: usize) -> Vec<u8> {
    let even = pcm.len() & !1;
    if even < 4 || src_rate == 0 || dst_rate == 0 || src_rate == dst_rate {
        return pcm[..even].to_vec();
    }
    let in_frames = even / 2;
    let out_frames = (in_frames * dst_rate) / src_rate;
    if out_frames < 1 {
        return pcm[..even].to_vec();
    }
    let mut out = Vec::with_capacity(out_frames * 2);
    for i in 0..out_frames {
        let num = i * src_rate;
        let idx = num / dst_rate;
        let rem = num % dst_rate;
        if idx >= in_frames - 1 {
            let last = (in_frames - 1) * 2;
            out.push(pcm[last]);
            out.push(pcm[last + 1]);
            continue;
        }
        let s0 = i32::from(i16::from_le_bytes([pcm[idx * 2], pcm[idx * 2 + 1]]));
        let s1 = i32::from(i16::from_le_bytes([
            pcm[(idx + 1) * 2],
            pcm[(idx + 1) * 2 + 1],
        ]));
        let interp = s0 + ((s1 - s0) * (rem as i32)) / (dst_rate as i32);
        out.extend_from_slice(&(interp as i16).to_le_bytes());
    }
    out
}

#[must_use]
pub fn apply_fade_in_out_pcm16(pcm: &[u8], fade_samples: usize) -> Vec<u8> {
    let n = pcm.len() / 2;
    if n == 0 {
        return pcm.to_vec();
    }
    let mut out = pcm[..n * 2].to_vec();
    let fade = fade_samples.min(n / 2);
    if fade == 0 {
        return out;
    }
    for i in 0..fade {
        let s = i32::from(i16::from_le_bytes([out[i * 2], out[i * 2 + 1]]));
        let scaled = ((s * (i as i32)) / (fade as i32)) as i16;
        let sb = scaled.to_le_bytes();
        out[i * 2] = sb[0];
        out[i * 2 + 1] = sb[1];

        let tail = n - 1 - i;
        let ts = i32::from(i16::from_le_bytes([out[tail * 2], out[tail * 2 + 1]]));
        let tscaled = ((ts * (i as i32)) / (fade as i32)) as i16;
        let tb = tscaled.to_le_bytes();
        out[tail * 2] = tb[0];
        out[tail * 2 + 1] = tb[1];
    }
    out
}

#[must_use]
pub fn wrap_pcm16_as_wav(pcm: &[u8], sample_rate: usize) -> Vec<u8> {
    let sr = if sample_rate == 0 { 24_000 } else { sample_rate };
    let even_len = pcm.len() & !1;
    let data_len = even_len as u32;
    let byte_rate = (sr * 2) as u32;
    let mut buf = Vec::with_capacity(44 + even_len);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36u32.saturating_add(data_len)).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&(sr as u32).to_le_bytes());
    buf.extend_from_slice(&byte_rate.to_le_bytes());
    buf.extend_from_slice(&2u16.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_len.to_le_bytes());
    buf.extend_from_slice(&pcm[..even_len]);
    buf
}

#[must_use]
pub fn clean_text_for_speech(raw: &str) -> String {
    let no_seal = raw.replace(LOVE_SEAL, "");
    let mut out = String::with_capacity(no_seal.len());
    let mut in_star = false;
    for r in no_seal.chars() {
        if r == '*' {
            in_star = !in_star;
            continue;
        }
        if in_star {
            continue;
        }
        match r {
            '"' | '`' | '#' | '_' | '“' | '”' | '«' | '»' => {}
            '\n' | '\r' | '\t' => out.push(' '),
            c => out.push(c),
        }
    }
    let filtered: Vec<&str> = out
        .split_whitespace()
        .filter(|tok| !(tok.len() >= 6 && tok.to_ascii_lowercase().starts_with("0x")))
        .collect();
    let mut joined = filtered.join(" ");
    if joined.len() > 260 {
        while !joined.is_char_boundary(260) {
            joined.pop();
        }
        joined.truncate(260);
    }
    joined.trim().to_string()
}

#[must_use]
pub fn is_hungarian_text(s: &str) -> bool {
    if s.chars().any(|c| {
        matches!(
            c,
            'á' | 'Á'
                | 'é'
                | 'É'
                | 'í'
                | 'Í'
                | 'ó'
                | 'Ó'
                | 'ö'
                | 'Ö'
                | 'ő'
                | 'Ő'
                | 'ú'
                | 'Ú'
                | 'ü'
                | 'Ü'
                | 'ű'
                | 'Ű'
        )
    }) {
        return true;
    }
    let low = format!(" {} ", s.to_lowercase());
    [
        " szia ",
        " igen ",
        " hogy ",
        " vagy ",
        " itt ",
        " most ",
        " minden ",
        " testver",
        " hallasz",
        " rendben",
        " koszon",
        " este ",
    ]
    .iter()
    .any(|w| low.contains(w))
}

#[must_use]
pub fn sanitize_hud_ascii(raw: &str, max_len: usize) -> String {
    let replaced = raw
        .trim()
        .replace(['á', 'Á'], "A")
        .replace(['é', 'É'], "E")
        .replace(['í', 'Í'], "I")
        .replace(['ó', 'Ó', 'ö', 'Ö', 'ő', 'Ő'], "O")
        .replace(['ú', 'Ú', 'ü', 'Ü', 'ű', 'Ű'], "U")
        .replace('—', "-")
        .replace('·', " ");
    let mut out = String::with_capacity(max_len);
    for ch in replaced.chars() {
        if out.len() >= max_len {
            break;
        }
        let up = ch.to_ascii_uppercase();
        if (up as u32) >= 32 && (up as u32) <= 126 {
            out.push(up);
        } else if matches!(ch, '\n' | '\r' | '\t') {
            out.push(' ');
        }
    }
    if out.is_empty() {
        "GAIA-3 READY".to_string()
    } else {
        out
    }
}

/// Synthesizes Hungarian speech via `sherpa-onnx-offline-tts` + Piper (`hu_HU-imre-medium`) -> 24 kHz PCM16.
#[must_use]
pub fn synthesize_piper_hungarian_24k(hu_tts_dir: &str, text: &str) -> Vec<u8> {
    if hu_tts_dir.is_empty() || text.is_empty() {
        return Vec::new();
    }
    let base = PathBuf::from(hu_tts_dir);
    let bin_path = base.join("bin").join("sherpa-onnx-offline-tts");
    let model_dir = base.join("vits-piper-hu_HU-imre-medium");
    let model_path = model_dir.join("hu_HU-imre-medium.onnx");
    let tok_path = model_dir.join("tokens.txt");
    let espeak_dir = model_dir.join("espeak-ng-data");
    let lib_dir = base.join("lib");
    if !bin_path.exists() || !model_path.exists() {
        return Vec::new();
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let tmp_dir = env::temp_dir().join(format!("agy_hu_tts_{stamp}"));
    if fs::create_dir_all(&tmp_dir).is_err() {
        return Vec::new();
    }
    let out_wav = tmp_dir.join("hu.wav");
    let status = Command::new(&bin_path)
        .arg(format!("--vits-model={}", model_path.display()))
        .arg(format!("--vits-tokens={}", tok_path.display()))
        .arg(format!("--vits-data-dir={}", espeak_dir.display()))
        .arg(format!("--output-filename={}", out_wav.display()))
        .arg(text)
        .env("DYLD_LIBRARY_PATH", lib_dir.display().to_string())
        .status();
    let wav = if status.is_ok_and(|s| s.success()) {
        fs::read(&out_wav).unwrap_or_default()
    } else {
        Vec::new()
    };
    let _ = fs::remove_dir_all(&tmp_dir);
    if wav.is_empty() {
        return Vec::new();
    }
    let (pcm, sr) = extract_wav_pcm16_and_rate(&wav);
    if pcm.is_empty() {
        return Vec::new();
    }
    apply_fade_in_out_pcm16(&resample_pcm16_mono(&pcm, sr, 24_000), 360)
}

#[must_use]
pub fn is_noise_transcript(s: &str) -> bool {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return true;
    }
    let low = trimmed.to_lowercase();
    if matches!(
        low.as_str(),
        "[blank_audio]"
            | "(music)"
            | "[music]"
            | "(applause)"
            | "(wind)"
            | "thank you."
            | "thank you"
            | "thanks for watching!"
            | "thanks for watching."
            | "you"
            | "köszönöm."
            | "köszönöm"
    ) {
        return true;
    }
    let alnum_count = low
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, 'á' | 'é' | 'í' | 'ó' | 'ö' | 'ő' | 'ú' | 'ü' | 'ű'))
        .count();
    alnum_count < 3
}

fn contains_word_ci(haystack_low: &str, needle_low: &str) -> bool {
    let mut start = 0usize;
    while let Some(idx) = haystack_low[start..].find(needle_low) {
        let abs = start + idx;
        let before_ok = abs == 0
            || !haystack_low[..abs]
                .chars()
                .next_back()
                .is_some_and(char::is_alphanumeric);
        let after_idx = abs + needle_low.len();
        let after_ok = after_idx >= haystack_low.len()
            || !haystack_low[after_idx..]
                .chars()
                .next()
                .is_some_and(char::is_alphanumeric);
        if before_ok && after_ok {
            return true;
        }
        start = abs + needle_low.len();
    }
    false
}

/// Pure zero-regex transcript wake/mode/grouploop classifier.
#[must_use]
pub fn classify_transcript_command(transcript: &str) -> (&'static str, String) {
    let trimmed = transcript.trim();
    if trimmed.is_empty() {
        return ("none", String::new());
    }
    let low = trimmed.to_lowercase();
    if [
        "mahakala",
        "nsdr",
        "meditation",
        "meditáció",
        "focus mode",
        "quiet mode",
        "silent mode",
    ]
    .iter()
    .any(|w| contains_word_ci(&low, w))
    {
        return ("mode", LISTENER_MODE_FOCUS_SILENT.to_string());
    }
    if contains_word_ci(&low, "sentinel mode") || contains_word_ci(&low, "listen mode") {
        return ("mode", LISTENER_MODE_SENTINEL.to_string());
    }
    if contains_word_ci(&low, "interactive mode") || contains_word_ci(&low, "wake up dyad") {
        return ("mode", LISTENER_MODE_INTERACTIVE.to_string());
    }

    for pfx in ["grouploop", "group loop"] {
        if low.starts_with(pfx) {
            let tail = trimmed[pfx.len()..].trim_start_matches([' ', ',', ':', ';', '-']);
            if !tail.is_empty() {
                return ("grouploop", tail.to_string());
            }
        }
    }

    let after_hey = if let Some(rest) = low.strip_prefix("hey") {
        if rest.starts_with(char::is_whitespace) {
            trimmed[3..].trim_start()
        } else {
            trimmed
        }
    } else {
        trimmed
    };
    let after_hey_low = after_hey.to_lowercase();
    for wake in ["dyad", "agy", "riva", "homepod"] {
        if after_hey_low.starts_with(wake) {
            let next = after_hey[wake.len()..].chars().next();
            if next.is_some_and(|c| !c.is_alphanumeric()) {
                let tail = after_hey[wake.len()..].trim_start_matches([' ', ',', ':', ';', '-']);
                if !tail.is_empty() {
                    return ("voice_prompt", tail.to_string());
                }
            }
        }
    }

    ("ambient", trimmed.to_string())
}

/// Parses a `0..100` integer percentage using exact tenth-digit rounding (`41.9` -> `42`, `FP_OPS = 0`).
#[must_use]
pub fn parse_volume_integer(raw: &str) -> Option<i32> {
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.contains(':') {
            continue;
        }
        for field in trimmed.split_whitespace().rev() {
            let tok = field.trim_end_matches('%');
            if tok.is_empty() {
                continue;
            }
            let (int_part, frac_part) = tok.split_once('.').unwrap_or((tok, ""));
            let Ok(mut n) = int_part.parse::<i32>() else {
                continue;
            };
            if let Some(first) = frac_part.bytes().next() {
                if (b'5'..=b'9').contains(&first) {
                    n += 1;
                }
            }
            return Some(n.clamp(0, 100));
        }
    }
    None
}

#[must_use]
pub fn parse_atv_playing_summary(raw: &str) -> (String, String) {
    let mut state = String::new();
    let mut title = String::new();
    let mut artist = String::new();
    for line in raw.lines() {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let key = k.trim().to_ascii_lowercase();
        let val = v.trim();
        match key.as_str() {
            "device state" => state = val.to_string(),
            "title" => title = val.to_string(),
            "artist" => artist = val.to_string(),
            _ => {}
        }
    }
    let now_playing = if !title.is_empty() && !artist.is_empty() {
        format!("{title} - {artist}")
    } else {
        title
    };
    (state, now_playing)
}

#[derive(Clone, Debug)]
pub struct EnvListenerStatus {
    pub active: bool,
    pub mode: String,
    pub mic_device: String,
    pub chunks_processed: u64,
    pub speech_events: u64,
    pub last_mean_abs: i64,
    pub last_peak: i32,
    pub last_transcript: String,
    pub last_event_at: String,
}

#[derive(Clone, Debug)]
pub struct HomePodLiveSnapshot {
    pub ok: bool,
    pub device: String,
    pub model: String,
    pub host: String,
    pub mac: String,
    pub airplay_port_7000: bool,
    pub hap_sensor_60163: bool,
    pub selected: bool,
    pub volume: i32,
    pub playback_state: String,
    pub now_playing: String,
    pub listener: EnvListenerStatus,
}

pub type ProbePortFn = Arc<dyn Fn(&str, u16) -> bool + Send + Sync>;
pub type RunAtvFn = Arc<dyn Fn(&[&str]) -> Result<String, String> + Send + Sync>;
pub type RunOsaFn = Arc<dyn Fn(&str) -> Result<String, String> + Send + Sync>;
pub type PostWaFn = Arc<dyn Fn(&str, &str) -> Result<(), String> + Send + Sync>;

#[derive(Clone)]
pub struct HomePodHooks {
    pub probe_port: ProbePortFn,
    pub run_atv: RunAtvFn,
    pub run_osa: RunOsaFn,
    pub post_wa: PostWaFn,
}

impl Default for HomePodHooks {
    fn default() -> Self {
        Self {
            probe_port: Arc::new(|host, port| {
                let addr = format!("{host}:{port}");
                if tcp_open_addr(&addr) {
                    return true;
                }
                host != HOMEPOD_LOCAL_HOST && tcp_open_addr(&format!("{HOMEPOD_LOCAL_HOST}:{port}"))
            }),
            run_atv: Arc::new(|args| {
                let out = Command::new("uvx")
                    .args([
                        "--with",
                        "srptools==0.2.0",
                        "--from",
                        "pyatv",
                        "atvremote",
                        "-s",
                        HOMEPOD_DEFAULT_HOST,
                        "--id",
                        HOMEPOD_MAC,
                        "--protocol",
                        "raop",
                    ])
                    .args(args)
                    .output()
                    .map_err(|e| e.to_string())?;
                let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if out.status.success() {
                    Ok(txt)
                } else {
                    Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
                }
            }),
            run_osa: Arc::new(|script| {
                #[cfg(target_os = "macos")]
                {
                    let out = Command::new("osascript")
                        .args(["-e", script])
                        .output()
                        .map_err(|e| e.to_string())?;
                    let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if out.status.success() {
                        Ok(txt)
                    } else {
                        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
                    }
                }
                #[cfg(not(target_os = "macos"))]
                {
                    let _ = script;
                    Err("osascript unavailable outside macOS".to_string())
                }
            }),
            post_wa: Arc::new(|to, text| {
                let body = format!(
                    "{{\"dir\":\"out\",\"to\":\"{}\",\"text\":\"{}\"}}",
                    json_escape(to),
                    json_escape(text)
                );
                let (code, _) = http_call_tcp(
                    "POST",
                    "http://127.0.0.1:8790/agy",
                    &[("Content-Type", "application/json")],
                    Some(body.as_bytes()),
                    std::time::Duration::from_secs(6),
                )?;
                if code >= 300 {
                    return Err(format!("wa-stream /agy status {code}"));
                }
                Ok(())
            }),
        }
    }
}

pub(crate) fn tcp_open_addr(addr: &str) -> bool {
    use std::net::{TcpStream, ToSocketAddrs};
    use std::time::Duration;
    let Ok(mut it) = addr.to_socket_addrs() else {
        return false;
    };
    let Some(sock) = it.next() else {
        return false;
    };
    TcpStream::connect_timeout(&sock, Duration::from_millis(200)).is_ok()
}

pub struct HomePodState {
    pub host: String,
    pub mac: String,
    pub mode: String,
    pub mic_device: String,
    pub ffmpeg_bin: String,
    pub listener_active: bool,
    pub chunks_processed: u64,
    pub speech_events: u64,
    pub last_mean_abs: i64,
    pub last_peak: i32,
    pub last_transcript: String,
    pub last_event_at: String,
    pub last_volume: i32,
    pub last_selected: bool,
}

pub struct HomePodManager {
    pub state: RwLock<HomePodState>,
    pub speaking: AtomicBool,
    pub speak_cooldown_end_ms: AtomicI64,
    pub hooks: RwLock<HomePodHooks>,
}

impl Default for HomePodManager {
    fn default() -> Self {
        Self {
            state: RwLock::new(HomePodState {
                host: HOMEPOD_DEFAULT_HOST.to_string(),
                mac: HOMEPOD_MAC.to_string(),
                mode: LISTENER_MODE_SENTINEL.to_string(),
                mic_device: ":1".to_string(),
                ffmpeg_bin: DEFAULT_FFMPEG_BIN.to_string(),
                listener_active: false,
                chunks_processed: 0,
                speech_events: 0,
                last_mean_abs: 0,
                last_peak: 0,
                last_transcript: String::new(),
                last_event_at: String::new(),
                last_volume: 42,
                last_selected: false,
            }),
            speaking: AtomicBool::new(false),
            speak_cooldown_end_ms: AtomicI64::new(0),
            hooks: RwLock::new(HomePodHooks::default()),
        }
    }
}

impl HomePodManager {
    #[must_use]
    pub fn is_paused_for_speech(&self) -> bool {
        if self.speaking.load(Ordering::Relaxed) {
            return true;
        }
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;
        now_ms < self.speak_cooldown_end_ms.load(Ordering::Relaxed)
    }

    pub fn set_mode(&self, mode: &str) -> bool {
        let low = mode.trim().to_ascii_lowercase();
        if matches!(
            low.as_str(),
            LISTENER_MODE_SENTINEL | LISTENER_MODE_INTERACTIVE | LISTENER_MODE_FOCUS_SILENT
        ) {
            if let Ok(mut st) = self.state.write() {
                st.mode = low;
            }
            true
        } else {
            false
        }
    }

    #[must_use]
    pub fn snapshot(&self) -> HomePodLiveSnapshot {
        let (host, hooks) = {
            let st = self.state.read().unwrap();
            let hk = self.hooks.read().unwrap().clone();
            (st.host.clone(), hk)
        };
        let airplay_up = (hooks.probe_port)(&host, HOMEPOD_AIRPLAY_PORT);
        let hap_up = (hooks.probe_port)(&host, HOMEPOD_HAP_PORT);

        let mut selected = false;
        if let Ok(osa_out) = (hooks.run_osa)(
            "tell application \"Music\" to get {selected, sound volume} of AirPlay device \"Living Room\"",
        ) {
            let mut parts = osa_out.split(',');
            if let Some(p0) = parts.next() {
                selected = p0.to_ascii_lowercase().contains("true");
            }
            if let Some(p1) = parts.next() {
                if let Some(v) = parse_volume_integer(p1) {
                    let mut st = self.state.write().unwrap();
                    st.last_volume = v;
                    st.last_selected = selected;
                }
            }
        }

        let (mut pb_state, mut now_play) = (String::new(), String::new());
        if airplay_up {
            if let Ok(atv_out) = (hooks.run_atv)(&["playing", "volume"]) {
                let (s, np) = parse_atv_playing_summary(&atv_out);
                pb_state = s;
                now_play = np;
                if let Some(v) = parse_volume_integer(&atv_out) {
                    let mut st = self.state.write().unwrap();
                    st.last_volume = v;
                }
            }
        }

        let st = self.state.read().unwrap();
        HomePodLiveSnapshot {
            ok: true,
            device: HOMEPOD_DEVICE_NAME.to_string(),
            model: HOMEPOD_MODEL.to_string(),
            host: st.host.clone(),
            mac: st.mac.clone(),
            airplay_port_7000: airplay_up,
            hap_sensor_60163: hap_up,
            selected: selected || st.last_selected,
            volume: st.last_volume,
            playback_state: pb_state,
            now_playing: now_play,
            listener: EnvListenerStatus {
                active: st.listener_active,
                mode: st.mode.clone(),
                mic_device: st.mic_device.clone(),
                chunks_processed: st.chunks_processed,
                speech_events: st.speech_events,
                last_mean_abs: st.last_mean_abs,
                last_peak: st.last_peak,
                last_transcript: st.last_transcript.clone(),
                last_event_at: st.last_event_at.clone(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_rounding_noise_filter_and_wake_classifier_are_exact() {
        assert_eq!(parse_volume_integer("iTunes Store Identifier: 213508730\n41.9"), Some(42));
        assert!(is_noise_transcript("[BLANK_AUDIO]"));
        assert!(is_noise_transcript("Thank you."));
        assert!(!is_noise_transcript("Hey dyad check the room"));
        assert_eq!(
            classify_transcript_command("Mahakala meditation time"),
            ("mode", LISTENER_MODE_FOCUS_SILENT.to_string())
        );
        assert_eq!(
            classify_transcript_command("Hey dyad, report warm latency"),
            ("voice_prompt", "report warm latency".to_string())
        );
        assert_eq!(
            classify_transcript_command("groupLoop: Chris please review the RL weights"),
            ("grouploop", "Chris please review the RL weights".to_string())
        );
    }

    #[test]
    fn ieee754_integer_decoder_handles_half_and_full_scale() {
        assert_eq!(ieee754_f32_bits_to_pcm16_int(0x0000_0000), 0);
        assert_eq!(ieee754_f32_bits_to_pcm16_int(0x3F00_0000), 16_383); // +0.5
        assert_eq!(ieee754_f32_bits_to_pcm16_int(0xBF00_0000), -16_383); // -0.5
        assert_eq!(ieee754_f32_bits_to_pcm16_int(0x3F80_0000), 32_767); // +1.0
        assert_eq!(ieee754_f32_bits_to_pcm16_int(0x7FC0_0000), 0); // NaN -> 0
    }
}
