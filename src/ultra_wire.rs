//! First-class `ULTRA-WIRE` bridge for MemPalace (`v3.12.0`, `:56708`), Hermes Agent
//! (`v0.23.4`, `:9119` + `gateway.sock`), and AAAK + `pTrn` wire frames.
//! Strictly zero floating-point arithmetic (`#![deny(clippy::float_arithmetic)]`).

use std::env;
use std::fs;
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::time::Duration;

use crate::asm_aarch64::fold_b3_seal_parts_asm;
use crate::ternary_model::encode_text_trits;

/// Family/love wire seal anchored by `kompress-super-ultra` / `BeeHive`.
pub const LOVE_SEAL: &str = "{<3,<3,<3}+1";

fn is_valid_kind(kind: &str) -> bool {
    !kind.is_empty()
        && kind
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn is_valid_b3(b3: &str) -> bool {
    b3.len() == 9 && b3.bytes().all(|b| matches!(b, b'0' | b'1' | b'T'))
}

fn is_valid_ptrn(ptrn: &str) -> bool {
    ptrn.len() == 24 && ptrn.bytes().all(|b| matches!(b, b'-' | b'0' | b'+'))
}

fn sanitize_kind(kind: &str) -> String {
    let mut out = String::with_capacity(kind.len().max(5));
    for b in kind.bytes() {
        if b.is_ascii_alphanumeric() || b == b'_' || b == b'-' {
            out.push(char::from(b));
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        out.push_str("pulse");
    }
    out
}

fn sanitize_payload(payload: &str) -> String {
    payload
        .replace("|0o0~~>", "|0o0_esc>")
        .replace(['\r', '\n'], " ")
}

#[derive(Clone, Debug)]
pub struct HermesStatus {
    pub home_exists: bool,
    pub gateway_state: String,
    pub code_version: String,
    pub pid: String,
    pub socket_exists: bool,
    pub state_db_exists: bool,
    pub port_9119_open: bool,
}

#[derive(Clone, Debug)]
pub struct MemPalaceStatus {
    pub home_exists: bool,
    pub identity: String,
    pub sqlite_mib: u64,
    pub port_56708_open: bool,
}

fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn tcp_open(port: u16) -> bool {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    TcpStream::connect_timeout(&addr, Duration::from_millis(150)).is_ok()
}

/// Extracts `"key":"val"` or `"key":123` from flat JSON without pulling in `serde`,
/// preserving escaped quotes (`\"`) and standard JSON escape sequences.
pub fn extract_json_scalar(raw: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\":");
    let idx = raw.find(&needle)?;
    let rest = raw[idx + needle.len()..].trim_start();
    if let Some(after_q) = rest.strip_prefix('"') {
        let mut out = String::new();
        let mut escaped = false;
        for ch in after_q.chars() {
            if escaped {
                match ch {
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    '/' => out.push('/'),
                    other => out.push(other),
                }
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                return Some(out);
            } else {
                out.push(ch);
            }
        }
        None
    } else {
        let end = rest
            .find([',', '}', ']', '\n', '\r', ' '])
            .unwrap_or(rest.len());
        let val = rest[..end].trim();
        if val.is_empty() {
            None
        } else {
            Some(val.to_string())
        }
    }
}

pub fn probe_hermes() -> HermesStatus {
    let hermes_home = home_dir().join(".hermes");
    let state_json = hermes_home.join("gateway_state.json");
    let raw = fs::read_to_string(&state_json).unwrap_or_default();
    HermesStatus {
        home_exists: hermes_home.exists(),
        gateway_state: extract_json_scalar(&raw, "gateway_state")
            .unwrap_or_else(|| "unknown".to_string()),
        code_version: extract_json_scalar(&raw, "code_version")
            .unwrap_or_else(|| "unknown".to_string()),
        pid: extract_json_scalar(&raw, "pid").unwrap_or_else(|| "none".to_string()),
        socket_exists: hermes_home.join("gateway.sock").exists(),
        state_db_exists: hermes_home.join("state.db").exists(),
        port_9119_open: tcp_open(9119),
    }
}

pub fn probe_mempalace() -> MemPalaceStatus {
    let home = home_dir();
    let mp_home = home.join(".mempalace");
    let identity = fs::read_to_string(mp_home.join("identity.txt"))
        .map(|s| s.lines().next().unwrap_or("").trim().to_string())
        .unwrap_or_default();
    let sqlite_path = home
        .join(".config")
        .join("mempalace")
        .join("palace")
        .join("chroma.sqlite3");
    let sqlite_mib = fs::metadata(&sqlite_path)
        .map(|m| m.len() / (1024 * 1024))
        .unwrap_or(0);
    MemPalaceStatus {
        home_exists: mp_home.exists(),
        identity,
        sqlite_mib,
        port_56708_open: tcp_open(56708),
    }
}

/// Formats a MemPalace AAAK dialect frame tagged with a 24-trit `pTrn` signature.
pub fn format_aaak_wire_frame(agent_code: &str, topic: &str, body: &str, stars: u8) -> String {
    let clean_stars = stars.clamp(1, 5);
    let star_str: String = "★".repeat(usize::from(clean_stars));
    let (plane, _, _) = encode_text_trits(body);
    let ptrn = plane.format_trits(24);
    format!(
        "SESSION:2026-11-26|{agent_code}|TOPIC:{topic}|pTrn:{ptrn}|{body}|{star_str}"
    )
}

/// Strictly validates `kind` and `payload` (rejecting delimiter injection) and seals with zero hash heap allocs.
pub fn pack_beehive_envelope_checked(kind: &str, payload: &str) -> Result<String, &'static str> {
    if !is_valid_kind(kind) {
        return Err("invalid envelope kind (allowed: [A-Za-z0-9_-]+)");
    }
    if payload.contains("|0o0~~>") || payload.contains('\r') || payload.contains('\n') {
        return Err("payload contains forbidden frame delimiter or newline");
    }
    let (_, b3_bytes) = fold_b3_seal_parts_asm(&[
        b"ANDROID_AGY:",
        LOVE_SEAL.as_bytes(),
        b"|kind:",
        kind.as_bytes(),
        b"|",
        payload.as_bytes(),
    ]);
    let b3 = std::str::from_utf8(&b3_bytes).unwrap_or("000000000");
    let (plane, _, _) = encode_text_trits(payload);
    let ptrn = plane.format_trits(24);
    let mut out = String::with_capacity(72 + kind.len() + payload.len());
    out.push_str("<~~0o0|ANDROID_AGY:");
    out.push_str(LOVE_SEAL);
    out.push_str("|b3:");
    out.push_str(b3);
    out.push_str("|pTrn:");
    out.push_str(&ptrn);
    out.push_str("|kind:");
    out.push_str(kind);
    out.push('|');
    out.push_str(payload);
    out.push_str("|0o0~~>");
    Ok(out)
}

/// Wraps a payload in a hardware-authenticated `{<3,<3,<3}+1` Android `AGY` wire envelope,
/// normalizing unsafe delimiters automatically.
pub fn pack_beehive_envelope(kind: &str, payload: &str) -> String {
    if let Ok(env) = pack_beehive_envelope_checked(kind, payload) {
        return env;
    }
    let clean_kind = sanitize_kind(kind);
    let clean_payload = sanitize_payload(payload);
    pack_beehive_envelope_checked(&clean_kind, &clean_payload)
        .expect("sanitized kind and payload always satisfy envelope invariants")
}

/// Verifies a `{<3,<3,<3}+1` wire envelope's delimiter safety, `b3` 9-trit seal, and optional `pTrn`.
pub fn verify_beehive_envelope(frame: &str) -> Result<(String, String), &'static str> {
    let prefix = "<~~0o0|ANDROID_AGY:{<3,<3,<3}+1|b3:";
    let after_prefix = frame
        .strip_prefix(prefix)
        .ok_or("missing ANDROID_AGY {<3,<3,<3}+1 prefix")?;
    let inner = after_prefix
        .strip_suffix("|0o0~~>")
        .ok_or("missing 0o0~~> suffix")?;
    let (b3_got, after_b3) = inner.split_once('|').ok_or("missing b3 delimiter")?;
    if !is_valid_b3(b3_got) {
        return Err("invalid b3 seal format or trit alphabet");
    }
    let (ptrn_opt, after_ptrn) = if let Some(rest) = after_b3.strip_prefix("pTrn:") {
        let (ptrn, rem) = rest.split_once('|').ok_or("missing pTrn delimiter")?;
        if !is_valid_ptrn(ptrn) {
            return Err("invalid pTrn format or width");
        }
        (Some(ptrn), rem)
    } else {
        (None, after_b3)
    };
    let after_kind_tag = after_ptrn
        .strip_prefix("kind:")
        .ok_or("missing kind tag")?;
    let (kind, payload) = after_kind_tag
        .split_once('|')
        .ok_or("missing kind/payload delimiter")?;
    if !is_valid_kind(kind) {
        return Err("invalid kind identifier");
    }
    if payload.contains("|0o0~~>") || payload.contains('\r') || payload.contains('\n') {
        return Err("payload contains forbidden terminator or newline");
    }
    let (_, expected_b3) = fold_b3_seal_parts_asm(&[
        b"ANDROID_AGY:",
        LOVE_SEAL.as_bytes(),
        b"|kind:",
        kind.as_bytes(),
        b"|",
        payload.as_bytes(),
    ]);
    if b3_got.as_bytes() != expected_b3 {
        return Err("b3 seal mismatch");
    }
    if let Some(ptrn_got) = ptrn_opt {
        let (plane, _, _) = encode_text_trits(payload);
        if ptrn_got != plane.format_trits(24) {
            return Err("pTrn signature mismatch");
        }
    }
    Ok((kind.to_string(), payload.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::asm_aarch64::fold_b3_seal_asm;

    #[test]
    fn aaak_wire_frame_contains_ptrn_and_stars() {
        let frame = format_aaak_wire_frame(
            "ALB",
            "ultra-wire",
            "MemPalace+Hermes+ANDROID_AGY",
            5,
        );
        assert!(frame.starts_with("SESSION:2026-11-26|ALB|TOPIC:ultra-wire|pTrn:"));
        assert!(frame.ends_with("|★★★★★"));
    }

    #[test]
    fn beehive_envelope_roundtrips_and_rejects_tamper_and_injection() {
        let env = pack_beehive_envelope("status", "voice=am_michael|mempalace=56708");
        assert!(env.starts_with("<~~0o0|ANDROID_AGY:{<3,<3,<3}+1|b3:"));
        assert!(env.ends_with("|0o0~~>"));
        let (kind, payload) = verify_beehive_envelope(&env).unwrap();
        assert_eq!(kind, "status");
        assert_eq!(payload, "voice=am_michael|mempalace=56708");

        let tampered = env.replace("am_michael", "tampered_x");
        assert!(verify_beehive_envelope(&tampered).is_err());

        assert!(pack_beehive_envelope_checked("bad kind!", "ok").is_err());
        assert!(pack_beehive_envelope_checked("status", "split|0o0~~>evil").is_err());
        assert!(pack_beehive_envelope_checked("status", "line1\nline2").is_err());

        let clean = pack_beehive_envelope("bad kind", "line1\nline2|0o0~~>");
        let (ck, cp) = verify_beehive_envelope(&clean).unwrap();
        assert_eq!(ck, "bad_kind");
        assert!(!cp.contains('\n'));
        assert!(!cp.contains("|0o0~~>"));

        // Accept envelopes without pTrn (such as pure Go edge envelopes).
        let go_payload = "ping=ok";
        let (_, b3_bytes) = fold_b3_seal_asm(
            format!("ANDROID_AGY:{LOVE_SEAL}|kind:heartbeat|{go_payload}").as_bytes(),
        );
        let b3 = std::str::from_utf8(&b3_bytes).unwrap();
        let go_frame =
            format!("<~~0o0|ANDROID_AGY:{LOVE_SEAL}|b3:{b3}|kind:heartbeat|{go_payload}|0o0~~>");
        assert_eq!(
            verify_beehive_envelope(&go_frame).unwrap(),
            ("heartbeat".to_string(), "ping=ok".to_string())
        );
    }

    #[test]
    fn json_scalar_extractor_parses_strings_and_numbers() {
        let sample = r#"{"pid":36494,"gateway_state":"running","code_version":"0.23.4"}"#;
        assert_eq!(extract_json_scalar(sample, "pid").as_deref(), Some("36494"));
        assert_eq!(
            extract_json_scalar(sample, "gateway_state").as_deref(),
            Some("running")
        );
        assert_eq!(
            extract_json_scalar(sample, "code_version").as_deref(),
            Some("0.23.4")
        );
    }

    #[test]
    fn json_scalar_extractor_unescapes_quotes_and_newlines() {
        let sample = r#"{"message":"handles the \"relevance\" weight\nline 2"}"#;
        assert_eq!(
            extract_json_scalar(sample, "message").as_deref(),
            Some("handles the \"relevance\" weight\nline 2")
        );
    }
}
