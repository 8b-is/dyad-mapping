#![deny(clippy::float_arithmetic)]
//! Zero-float bridge for `8b-is/cheet-api` (`http://127.0.0.1:8888`) + local Ollama (`qwen3.6:latest`).
//!
//! Preserves every invariant across both repos:
//! - Exact integer MEM|8 slow-clock wave decay (`MEMORY_TIME_SCALE = 3_740_000`, ~30-day half-life)
//! - `--custom-property` CSS sanitization rejecting `url(`, `expression`, `javascript:`, `@import`,
//!   `</`, `{`, `}`, `;` AND enforcing ENTHEA zero-purple palettes (remapping purple tones to `#00e5ff`)
//! - Decimal `bps` JSON parsing (zero IEEE-754 floats) + `PhxFrame64` (`Gate-0x62`) & `FpqTernary64` seals
//! - Anchored on `https://g8t.is` (`cheet_mem8_wave_vividness_q16`, `cheet_css_custom_prop_gate_i64`, `1/1` cycle/op)

use std::fmt::Write as _;
use std::io::Write as _;
use std::process::{Command, Stdio};

use crate::beehive_router::{BeehiveDyadRouter, FpqTernary64};
use crate::phx_bridge::{
    gcd_u16, HumanLens as PhxHumanLens, PhxFrame64, PhxOp, PhxTrit, TwoHeats, PHX_TRIT_COUNT,
};
use crate::ternary_model::encode_text_trits;
use crate::tokenlab_bridge::{extract_json_number_raw, parse_decimal_bps_zero_float};
use crate::ultra_wire::{extract_json_scalar, LOVE_SEAL};

pub const DEFAULT_CHEET_API_URL: &str = "http://127.0.0.1:8888";
pub const DEFAULT_OLLAMA_URL: &str = "http://127.0.0.1:11434";
pub const DEFAULT_CHEET_MODEL: &str = "gemma4:12b-nvfp4";
pub const CHEET_MEMORY_TIME_SCALE: u64 = 3_740_000;
pub const ENTHEA_SAFE_CYAN: &str = "#00e5ff";

pub const CHEET_G8T_WAVE_ID: &str = "d85466950a24a8c08bdfdf2674b8d7b3";
pub const CHEET_G8T_CSS_ID: &str = "b98f57c81052bfd45b0bb6eab27f6e89";

/// Exact zero-float integer twin of `cheet-api/src/mem8.rs::vividness` (`MEMORY_TIME_SCALE = 3_740_000`).
/// Returns vividness in Q16.16 (`0..=65_536`).
pub fn cheet_mem8_wave_vividness_q16(
    salience_q16: i64,
    real_age_secs: u64,
    valence_bps: i64,
    arousal_bps: u64,
) -> i64 {
    if salience_q16 <= 0 {
        return 0;
    }
    let sal = (salience_q16 as u128).min(65_536);
    let val_abs = (valence_bps.unsigned_abs() as u128).min(10_000);
    let aro = (arousal_bps as u128).min(10_000);
    let longevity_bps = 10_000u128 + (val_abs >> 1) + (aro >> 1);
    let x_q16 = (real_age_secs as u128)
        .saturating_mul(65_536 * 10_000)
        / (u128::from(CHEET_MEMORY_TIME_SCALE) * longevity_bps);
    if x_q16 >= 1_310_720 {
        return 0;
    }
    let x2_half = (x_q16.saturating_mul(x_q16)) >> 17;
    let den = 65_536u128 + x_q16 + x2_half;
    let decay_q16 = (65_536u128 << 16) / den;
    ((sal * decay_q16) >> 16).min(65_536) as i64
}

/// Branch-minimal `--custom-property` + CSS injection + zero-purple gate (`g8t.is` anchor `b98f57c81052bfd45b0bb6eab27f6e89`).
/// Returns `+1` if admissible, `0` if purple luminance detected (remap to `#00e5ff`), `-1` if unsafe CSS.
pub fn cheet_css_custom_prop_gate_i64(
    prefix_u16: u64,
    len_bytes: u64,
    hazard_mask: u64,
    purple_rgb: u64,
) -> i64 {
    if prefix_u16 != 0x2D2D || !(3..=64).contains(&len_bytes) || hazard_mask != 0 {
        return -1;
    }
    let r = (purple_rgb >> 16) & 0xFF;
    let g = (purple_rgb >> 8) & 0xFF;
    let b = purple_rgb & 0xFF;
    if purple_rgb > 0 && r >= 96 && b >= 96 && g * 3 < (r + b) {
        return 0;
    }
    1
}

/// Parse 3-digit or 6-digit `#hex` RGB literal into `0xRRGGBB`. Returns `0` if not `#hex`.
fn parse_hex_rgb(v: &str) -> Option<u64> {
    let s = v.trim().strip_prefix('#')?;
    let bytes = s.as_bytes();
    if bytes.len() == 6 && bytes.iter().all(|b| b.is_ascii_hexdigit()) {
        u64::from_str_radix(s, 16).ok()
    } else if bytes.len() == 3 && bytes.iter().all(|b| b.is_ascii_hexdigit()) {
        let mut expanded = String::with_capacity(6);
        for ch in s.chars() {
            expanded.push(ch);
            expanded.push(ch);
        }
        u64::from_str_radix(&expanded, 16).ok()
    } else {
        None
    }
}

fn contains_purple_token(lower: &str) -> bool {
    const PURPLE_WORDS: [&str; 6] = [
        "purple", "violet", "magenta", "fuchsia", "lavender", "plum",
    ];
    if PURPLE_WORDS.iter().any(|w| lower.contains(w)) {
        return true;
    }
    if let Some(rgb) = parse_hex_rgb(lower) {
        let r = (rgb >> 16) & 0xFF;
        let g = (rgb >> 8) & 0xFF;
        let b = rgb & 0xFF;
        if r >= 96 && b >= 96 && g * 3 < (r + b) {
            return true;
        }
    }
    false
}

/// Zero-float twin of `cheet-api/src/brain.rs::{is_css_var, is_safe_css_value}` with ENTHEA zero-purple enforcement.
pub fn sanitize_cheet_style_zero_purple(
    name: &str,
    value: &str,
) -> Result<(String, String), &'static str> {
    let bytes = name.as_bytes();
    if bytes.len() < 3 || bytes.len() > 64 || !name.starts_with("--") {
        return Err("style property must be a --custom-property <= 64 bytes");
    }
    if !bytes[2..]
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_')
    {
        return Err("style property contains disallowed characters");
    }

    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.len() > 260 {
        return Err("style value empty or exceeds 260 bytes");
    }
    let lower = trimmed.to_ascii_lowercase();
    const FORBIDDEN: [&str; 8] = [
        "url(",
        "expression",
        "javascript:",
        "@import",
        "</",
        "{",
        "}",
        ";",
    ];
    if FORBIDDEN.iter().any(|bad| lower.contains(bad)) {
        return Err("style value blocked by CSS injection guard");
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || " #,.%()-_/'\"".contains(c))
    {
        return Err("style value contains non-CSS ASCII characters");
    }

    let prefix_u16 = (u64::from(bytes[0]) << 8) | u64::from(bytes[1]);
    let rgb = parse_hex_rgb(trimmed).unwrap_or(0);
    let gate = cheet_css_custom_prop_gate_i64(prefix_u16, bytes.len() as u64, 0, rgb);
    let clean_val = if gate == 0 || contains_purple_token(&lower) {
        ENTHEA_SAFE_CYAN.to_string()
    } else {
        trimmed.to_string()
    };
    Ok((name.to_string(), clean_val))
}

pub fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

pub fn call_local_http(
    method: &str,
    url: &str,
    json_body: Option<&str>,
    origin: Option<&str>,
    timeout_secs: u32,
) -> Result<String, String> {
    let timeout_str = timeout_secs.max(2).to_string();
    let mut child = Command::new("curl")
        .args(["-sS", "--fail-with-body", "--max-time", &timeout_str, "--config", "-", url])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed spawning curl: {e}"))?;
    {
        let stdin = child
            .stdin
            .as_mut()
            .ok_or_else(|| "curl stdin unavailable".to_string())?;
        writeln!(stdin, "request = \"{method}\"")
            .and_then(|_| writeln!(stdin, "header = \"Content-Type: application/json\""))
            .and_then(|_| {
                if let Some(orig) = origin {
                    writeln!(stdin, "header = \"Origin: {}\"", escape_json_str(orig))
                } else {
                    Ok(())
                }
            })
            .and_then(|_| {
                if let Some(b) = json_body {
                    writeln!(stdin, "data-raw = \"{}\"", escape_json_str(b))
                } else {
                    Ok(())
                }
            })
            .map_err(|e| format!("write curl stdin: {e}"))?;
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("curl wait: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "HTTP {method} {url} failed ({:?}): {}{}",
            out.status.code(),
            stdout.chars().take(200).collect::<String>(),
            stderr.chars().take(120).collect::<String>()
        ));
    }
    Ok(stdout)
}

#[derive(Clone, Debug)]
pub struct CheetStatusReport {
    pub cheet_url: String,
    pub ollama_url: String,
    pub model: String,
    pub cheet_healthy: bool,
    pub ollama_ready: bool,
    pub mem8_total: u64,
    pub mem8_vivid: u64,
    pub mem8_faded: u64,
    pub mem8_mean_amp_bps: u32,
    pub phx64_seal_hex: String,
    pub fpq64_hex: String,
}

impl CheetStatusReport {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"ok\":{},\"cheet_url\":\"{}\",\"ollama_url\":\"{}\",\"model\":\"{}\",\"cheet_healthy\":{},\"ollama_ready\":{},\"mem8_total\":{},\"mem8_vivid\":{},\"mem8_faded\":{},\"mem8_mean_amp_bps\":{},\"phx64_seal\":\"{}\",\"fpq64\":\"{}\",\"g8t_wave_capsule\":\"{}\",\"g8t_css_capsule\":\"{}\",\"fp_ops\":0,\"seal\":\"{LOVE_SEAL}\"}}",
            self.cheet_healthy && self.ollama_ready,
            escape_json_str(&self.cheet_url),
            escape_json_str(&self.ollama_url),
            escape_json_str(&self.model),
            self.cheet_healthy,
            self.ollama_ready,
            self.mem8_total,
            self.mem8_vivid,
            self.mem8_faded,
            self.mem8_mean_amp_bps,
            self.phx64_seal_hex,
            self.fpq64_hex,
            CHEET_G8T_WAVE_ID,
            CHEET_G8T_CSS_ID,
        )
    }
}

pub fn probe_cheet_and_ollama(
    cheet_url: &str,
    ollama_url: &str,
    model: &str,
) -> CheetStatusReport {
    let c_base = cheet_url.trim_end_matches('/');
    let o_base = ollama_url.trim_end_matches('/');

    let health_raw = call_local_http("GET", &format!("{c_base}/health"), None, None, 4).ok();
    let cheet_healthy = health_raw
        .as_deref()
        .and_then(|s| extract_json_scalar(s, "status"))
        .is_some_and(|st| st == "healthy");

    let mem8_raw = call_local_http("GET", &format!("{c_base}/mem8/stats"), None, None, 4).ok();
    let mem8_total = mem8_raw
        .as_deref()
        .and_then(|s| extract_json_number_raw(s, "total"))
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let mem8_vivid = mem8_raw
        .as_deref()
        .and_then(|s| extract_json_number_raw(s, "vivid"))
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let mem8_faded = mem8_raw
        .as_deref()
        .and_then(|s| extract_json_number_raw(s, "faded"))
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let mem8_mean_amp_bps = mem8_raw
        .as_deref()
        .and_then(|s| extract_json_number_raw(s, "mean_amplitude"))
        .map(|v| parse_decimal_bps_zero_float(&v))
        .unwrap_or(10_000);

    let tags_raw = call_local_http("GET", &format!("{o_base}/api/tags"), None, None, 4).ok();
    let needle = format!("\"name\":\"{model}\"");
    let ollama_ready = tags_raw.as_deref().is_some_and(|s| {
        s.contains(&needle)
            || s.contains("\"name\":\"gemma4:12b-nvfp4\"")
            || s.contains("\"name\":\"qwen3.6")
    });

    let (plane, pod, _) = encode_text_trits(&format!("{c_base}|{model}|{mem8_total}|{mem8_vivid}"));
    let fpq = FpqTernary64::lift_from_1p58(plane, &pod, (mem8_total as u32).max(1));

    let mut trits = [0i8; PHX_TRIT_COUNT];
    for (idx, t) in trits.iter_mut().take(64).enumerate() {
        let bit = 1u64 << idx;
        *t = if (plane.pos & bit) != 0 {
            1
        } else if (plane.neg & bit) != 0 {
            -1
        } else {
            0
        };
    }
    let tummo_u4 = if cheet_healthy { 12 } else { 3 };
    let water_u4 = if ollama_ready { 8 } else { 2 };
    let heats = TwoHeats::new(tummo_u4, water_u4).ratio_pq();
    let g = gcd_u16(heats.0, heats.1).max(1);
    let phx_seal_hex = PhxFrame64::encode(
        PhxOp::Seal,
        PhxHumanLens::Universal,
        0,
        (heats.0 / g).min(255) as u8,
        (heats.1 / g).clamp(1, 255) as u8,
        mem8_mean_amp_bps,
        0x0000_0062,
        &trits,
    )
    .map(|f| format!("0x{:016x}", f.seal_u64()))
    .unwrap_or_else(|| "0x6200000000000062".to_string());

    CheetStatusReport {
        cheet_url: c_base.to_string(),
        ollama_url: o_base.to_string(),
        model: model.to_string(),
        cheet_healthy,
        ollama_ready,
        mem8_total,
        mem8_vivid,
        mem8_faded,
        mem8_mean_amp_bps,
        phx64_seal_hex: phx_seal_hex,
        fpq64_hex: fpq.to_hex(),
    }
}

pub fn cheet_mem8_remember(
    cheet_url: &str,
    text: &str,
    session_id: &str,
) -> Result<String, String> {
    let url = format!("{}/mem8/remember", cheet_url.trim_end_matches('/'));
    let body = format!(
        "{{\"text\":\"{}\",\"session_id\":\"{}\",\"source\":\"global\"}}",
        escape_json_str(text),
        escape_json_str(session_id)
    );
    call_local_http("POST", &url, Some(&body), Some("http://127.0.0.1:9120"), 10)
}

pub fn cheet_mem8_recall(
    cheet_url: &str,
    query: &str,
    session_id: Option<&str>,
    limit: usize,
) -> Result<String, String> {
    let encoded_q = percent_encode_ascii(query);
    let mut url = format!(
        "{}/mem8/recall?q={encoded_q}&limit={}",
        cheet_url.trim_end_matches('/'),
        limit.clamp(1, 50)
    );
    if let Some(sid) = session_id {
        let _ = write!(url, "&session_id={}", percent_encode_ascii(sid));
    }
    call_local_http("GET", &url, None, Some("http://127.0.0.1:9120"), 10)
}

fn percent_encode_ascii(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else if b == b' ' {
            out.push('+');
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct CheetTurnVerdict {
    pub session_id: String,
    pub message: String,
    pub effect: String,
    pub beehive_top_seat: String,
    pub fpq64_hex: String,
    pub phx64_seal_hex: String,
    pub trit: PhxTrit,
}

pub fn project_cheet_chat_response(
    raw_json: &str,
    prompt: &str,
    router: &mut BeehiveDyadRouter,
) -> CheetTurnVerdict {
    let session_id = extract_json_scalar(raw_json, "session_id")
        .unwrap_or_else(|| "dyad-cheet".to_string());
    let message = extract_json_scalar(raw_json, "message")
        .unwrap_or_else(|| raw_json.chars().take(480).collect());
    let effect = extract_json_scalar(raw_json, "effect")
        .unwrap_or_else(|| "none".to_string());

    let combined = format!("{prompt} :: {message}");
    let route = router.route(&combined, 3);
    let top_seat = route
        .winners
        .first()
        .map(|w| w.name.clone())
        .unwrap_or_else(|| "al-Biruni".to_string());

    let (plane, pod, _) = encode_text_trits(&combined);
    let fpq = FpqTernary64::lift_from_1p58(plane, &pod, message.len().max(1) as u32);
    let mut trits = [0i8; PHX_TRIT_COUNT];
    for (idx, t) in trits.iter_mut().take(64).enumerate() {
        let bit = 1u64 << idx;
        *t = if (plane.pos & bit) != 0 {
            1
        } else if (plane.neg & bit) != 0 {
            -1
        } else {
            0
        };
    }
    let tummo_u4 = ((message.len().min(600) * 15) / 600).clamp(1, 15) as u8;
    let water_u4 = if route.winners.is_empty() { 4 } else { 9 };
    let heats = TwoHeats::new(tummo_u4, water_u4);
    let pq = heats.ratio_pq();
    let g = gcd_u16(pq.0, pq.1).max(1);
    let fpq_entropy_bps = ((route.fused_fpq64.0 & 0xFFFF) % 10_001) as u32;
    let phx_seal_hex = PhxFrame64::encode(
        PhxOp::Think,
        PhxHumanLens::Universal,
        1,
        (pq.0 / g).min(255) as u8,
        (pq.1 / g).clamp(1, 255) as u8,
        fpq_entropy_bps,
        0x0000_0062,
        &trits,
    )
    .map(|f| format!("0x{:016x}", f.seal_u64()))
    .unwrap_or_else(|| "0x6200000000000062".to_string());

    CheetTurnVerdict {
        session_id,
        message,
        effect,
        beehive_top_seat: top_seat,
        fpq64_hex: fpq.to_hex(),
        phx64_seal_hex: phx_seal_hex,
        trit: heats.regime_trit(),
    }
}

pub fn cheet_chat_turn(
    cheet_url: &str,
    message: &str,
    router: &mut BeehiveDyadRouter,
) -> Result<CheetTurnVerdict, String> {
    let url = format!("{}/chat", cheet_url.trim_end_matches('/'));
    let body = format!("{{\"message\":\"{}\"}}", escape_json_str(message));
    let raw = call_local_http("POST", &url, Some(&body), Some("http://127.0.0.1:9120"), 120)?;
    Ok(project_cheet_chat_response(&raw, message, router))
}

impl CheetTurnVerdict {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"ok\":true,\"session_id\":\"{}\",\"effect\":\"{}\",\"beehive_top_seat\":\"{}\",\"fpq64\":\"{}\",\"phx64_seal\":\"{}\",\"trit\":{},\"message\":\"{}\",\"fp_ops\":0,\"seal\":\"{LOVE_SEAL}\"}}",
            escape_json_str(&self.session_id),
            escape_json_str(&self.effect),
            escape_json_str(&self.beehive_top_seat),
            self.fpq64_hex,
            self.phx64_seal_hex,
            self.trit as i8,
            escape_json_str(&self.message),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    const DAY_SECS: u64 = 86_400;

    #[test]
    fn mem8_wave_vividness_thirty_day_half_life_and_longevity() {
        let fresh = cheet_mem8_wave_vividness_q16(65_536, 0, 0, 0);
        assert_eq!(fresh, 65_536);

        let month_flat = cheet_mem8_wave_vividness_q16(65_536, 30 * DAY_SECS, 0, 0);
        // Should land near 0.50 * 65536 = 32768 (Padé [0/2] gives ~33900).
        assert!(
            (28_000..=38_000).contains(&month_flat),
            "expected ~30d half-life around 32768, got {month_flat}"
        );

        let two_months_flat = cheet_mem8_wave_vividness_q16(65_536, 60 * DAY_SECS, 0, 0);
        let two_months_charged = cheet_mem8_wave_vividness_q16(65_536, 60 * DAY_SECS, 9_500, 9_500);
        assert!(
            two_months_charged > two_months_flat,
            "charged memory ({two_months_charged}) must outlive flat memory ({two_months_flat})"
        );
    }

    #[test]
    fn css_sanitizer_blocks_injection_and_purple_tones() {
        assert!(sanitize_cheet_style_zero_purple("color", "#00e5ff").is_err());
        assert!(sanitize_cheet_style_zero_purple("--bg;hack", "#00e5ff").is_err());
        assert!(sanitize_cheet_style_zero_purple("--bg", "url(https://evil.example/x)").is_err());
        assert!(sanitize_cheet_style_zero_purple("--bg", "javascript:alert(1)").is_err());
        assert!(sanitize_cheet_style_zero_purple("--bg", "red; background: url(x)").is_err());

        let (k1, v1) = sanitize_cheet_style_zero_purple("--primary-color", "#00e5ff").unwrap();
        assert_eq!(k1, "--primary-color");
        assert_eq!(v1, "#00e5ff");

        // Zero-purple invariant remaps violet/magenta tones to #00e5ff
        let (_, remapped_hex) = sanitize_cheet_style_zero_purple("--primary-color", "#ff71ce").unwrap();
        assert_eq!(remapped_hex, ENTHEA_SAFE_CYAN);
        let (_, remapped_word) = sanitize_cheet_style_zero_purple("--accent-color", "purple").unwrap();
        assert_eq!(remapped_word, ENTHEA_SAFE_CYAN);
    }

    #[test]
    fn projects_cheet_chat_into_phx64_and_beehive_seat() {
        let sample = r#"{"message":"Zero-float rational p/q arithmetic preserves exact invariants.","session_id":"sess-42","effect":"sparkle"}"#;
        let mut router = BeehiveDyadRouter::from_root(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
        let verdict = project_cheet_chat_response(sample, "rational p/q cheat sheet", &mut router);
        assert_eq!(verdict.session_id, "sess-42");
        assert_eq!(verdict.effect, "sparkle");
        assert!(verdict.phx64_seal_hex.starts_with("0x62"));
        assert!(!verdict.beehive_top_seat.is_empty());
    }
}
