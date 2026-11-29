#![deny(clippy::float_arithmetic)]
//! Zero-float AMD Token Lab (`https://api.tokenlab.amd.com/v1` + `/v1/systemone`) bridge.
//! Reads API key strictly at runtime from `AMD_TOKENLAB_API_KEY` or `~/.config/amd-tokenlab/api_key`
//! and passes `Authorization` to `curl --config -` via stdin so secrets never appear in argv/ps.
//! Converts JSON decimal probabilities purely in integer characters -> `bps` (`0..=10000`) ->
//! exact `RationalPQ` -> `TwoHeats` -> `PhxFrame64` (`Gate-0x62`).

use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::beehive_router::BeehiveDyadRouter;
use crate::dyadic::RationalPQ;
use crate::phx_bridge::{
    gcd_u16, HumanLens as PhxHumanLens, PhxFrame64, PhxOp, PhxTrit, TwoHeats, PHX_TRIT_COUNT,
};
use crate::ultra_wire::{extract_json_scalar, LOVE_SEAL};

pub const TOKENLAB_BASE_URL: &str = "https://api.tokenlab.amd.com/v1";
pub const TOKENLAB_G8T_SYSTEMONE_ID: &str = "e695a39a63b48b188adc9aacd45c5c99";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TokenLabModelSpec {
    pub id: &'static str,
    pub family: &'static str,
    pub modality: &'static str,
    pub input_micro_pts_per_1m: u32,
    pub output_micro_pts_per_1m: u32,
    pub endpoint: &'static str,
}

pub const TOKENLAB_MODELS: &[TokenLabModelSpec] = &[
    TokenLabModelSpec {
        id: "d3-flash",
        family: "vLLM-SR",
        modality: "Decisions (text/img/vid)",
        input_micro_pts_per_1m: 35,
        output_micro_pts_per_1m: 0,
        endpoint: "/v1/systemone",
    },
    TokenLabModelSpec {
        id: "d3",
        family: "vLLM-SR",
        modality: "Decisions (text/img/vid)",
        input_micro_pts_per_1m: 35,
        output_micro_pts_per_1m: 0,
        endpoint: "/v1/systemone",
    },
    TokenLabModelSpec {
        id: "Clef",
        family: "Cloudflare 27B",
        modality: "Decisions (text/img)",
        input_micro_pts_per_1m: 35,
        output_micro_pts_per_1m: 0,
        endpoint: "/v1/systemone",
    },
    TokenLabModelSpec {
        id: "DeepSeek-V4.1-Flash",
        family: "DeepSeek",
        modality: "VLM (Vision+Text)",
        input_micro_pts_per_1m: 280,
        output_micro_pts_per_1m: 560,
        endpoint: "/v1/chat/completions",
    },
    TokenLabModelSpec {
        id: "DeepSeek-V4-Flash",
        family: "DeepSeek",
        modality: "LLM (Text)",
        input_micro_pts_per_1m: 140,
        output_micro_pts_per_1m: 280,
        endpoint: "/v1/chat/completions",
    },
    TokenLabModelSpec {
        id: "Qwen3.8-27B",
        family: "Qwen",
        modality: "VLM (Vision+Text)",
        input_micro_pts_per_1m: 35,
        output_micro_pts_per_1m: 70,
        endpoint: "/v1/chat/completions",
    },
    TokenLabModelSpec {
        id: "Gemma-4-31B-IT",
        family: "Google",
        modality: "VLM (Vision+Text)",
        input_micro_pts_per_1m: 35,
        output_micro_pts_per_1m: 70,
        endpoint: "/v1/chat/completions",
    },
    TokenLabModelSpec {
        id: "MiniCPM-V-4.7-35B-A3B",
        family: "OpenBMB",
        modality: "VLM (Vision+Text)",
        input_micro_pts_per_1m: 35,
        output_micro_pts_per_1m: 70,
        endpoint: "/v1/chat/completions",
    },
    TokenLabModelSpec {
        id: "MiniCPM5-2B",
        family: "OpenBMB",
        modality: "LLM (Text)",
        input_micro_pts_per_1m: 35,
        output_micro_pts_per_1m: 70,
        endpoint: "/v1/chat/completions",
    },
    TokenLabModelSpec {
        id: "MiniCPM-V-4.7-1B",
        family: "OpenBMB",
        modality: "VLM (Vision+Text)",
        input_micro_pts_per_1m: 35,
        output_micro_pts_per_1m: 70,
        endpoint: "/v1/chat/completions",
    },
];

/// Zero-float decimal probability parser: `"0.9990925"` -> `9991` bps (`0..=10000`).
pub fn parse_decimal_bps_zero_float(raw: &str) -> u32 {
    let s = raw.trim();
    if s.is_empty() || s.starts_with('-') {
        return 0;
    }
    let (int_part, frac_part) = match s.split_once('.') {
        Some((i, f)) => (i.trim(), f.trim()),
        None => (s, ""),
    };
    let int_val: u32 = int_part.parse().unwrap_or(0);
    if int_val >= 1 {
        return 10_000;
    }
    let mut digits = [0u32; 5];
    let mut count = 0usize;
    for b in frac_part.bytes() {
        if b.is_ascii_digit() {
            digits[count] = u32::from(b - b'0');
            count += 1;
            if count == 5 {
                break;
            }
        } else {
            break;
        }
    }
    let mut bps = digits[0] * 1000 + digits[1] * 100 + digits[2] * 10 + digits[3];
    if digits[4] >= 5 {
        bps += 1;
    }
    bps.min(10_000)
}

pub fn extract_json_number_raw(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\":");
    let pos = json.find(&needle)?;
    let rest = json[pos + needle.len()..].trim_start();
    let end = rest
        .bytes()
        .position(|b| !matches!(b, b'0'..=b'9' | b'.' | b'-' | b'+'))
        .unwrap_or(rest.len());
    if end == 0 {
        None
    } else {
        Some(rest[..end].to_string())
    }
}

pub fn bps_to_rational(bps: u32) -> RationalPQ {
    RationalPQ::new(i128::from(bps.min(10_000)), 10_000).unwrap_or(RationalPQ::ZERO)
}

#[derive(Clone, Debug)]
pub struct SystemOneVerdict {
    pub model: String,
    pub tier_choice: String,
    pub noul_bps: u32,
    pub score_bps: u32,
    pub confidence_pq: RationalPQ,
    pub two_heats_pq: (u16, u16),
    pub trit: PhxTrit,
    pub phx64_seal_hex: String,
    pub beehive_top_seat: String,
    pub raw_id: String,
}

impl SystemOneVerdict {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"ok\":true,\"model\":\"{}\",\"choice\":\"{}\",\"noul_bps\":{},\"score_bps\":{},\"confidence_pq\":\"{}\",\"two_heats_pq\":\"{}/{}\",\"trit\":{},\"phx64_seal\":\"{}\",\"beehive_top_seat\":\"{}\",\"id\":\"{}\",\"fp_ops\":0,\"g8t_capsule\":\"{}\",\"seal\":\"{LOVE_SEAL}\"}}",
            self.model,
            self.tier_choice,
            self.noul_bps,
            self.score_bps,
            self.confidence_pq,
            self.two_heats_pq.0,
            self.two_heats_pq.1,
            self.trit as i8,
            self.phx64_seal_hex,
            self.beehive_top_seat,
            self.raw_id,
            TOKENLAB_G8T_SYSTEMONE_ID,
        )
    }
}

pub fn project_systemone_response_zero_float(
    raw_json: &str,
    default_model: &str,
    situation: &str,
    router: &mut BeehiveDyadRouter,
) -> SystemOneVerdict {
    let model = extract_json_scalar(raw_json, "model").unwrap_or_else(|| default_model.to_string());
    let raw_id = extract_json_scalar(raw_json, "id").unwrap_or_else(|| "offline-local".to_string());
    let tier_choice = extract_json_scalar(raw_json, "choice").unwrap_or_else(|| "Hardware".to_string());
    let noul_bps = extract_json_number_raw(raw_json, "noul")
        .map(|s| parse_decimal_bps_zero_float(&s))
        .unwrap_or(5_000);
    let score_bps = extract_json_number_raw(raw_json, "score")
        .map(|s| parse_decimal_bps_zero_float(&s))
        .unwrap_or(5_000);
    let conf_pq = bps_to_rational(noul_bps);

    let trit = if noul_bps >= 6_667 {
        PhxTrit::Pos
    } else if noul_bps <= 3_333 {
        PhxTrit::Neg
    } else {
        PhxTrit::Zero
    };

    let tummo_u4 = ((score_bps * 15) / 10_000).min(15) as u8;
    let water_u4 = (((10_000 - noul_bps) * 15) / 10_000).min(15) as u8;
    let heats = TwoHeats::new(tummo_u4, water_u4);
    let heats_pq = heats.ratio_pq();

    let route = router.route(situation, 3);
    let top_seat = route
        .winners
        .first()
        .map(|w| w.name.clone())
        .unwrap_or_else(|| "al-Biruni".to_string());

    let mut trits = [0i8; PHX_TRIT_COUNT];
    for (idx, t) in trits.iter_mut().take(16).enumerate() {
        *t = if matches!(trit, PhxTrit::Pos) && idx % 3 != 2 {
            1
        } else if matches!(trit, PhxTrit::Neg) && idx % 3 == 0 {
            -1
        } else {
            0
        };
    }
    let g = gcd_u16(heats_pq.0, heats_pq.1).max(1);
    let frame = PhxFrame64::encode(
        PhxOp::Prove,
        PhxHumanLens::Universal,
        1,
        (heats_pq.0 / g).min(255) as u8,
        (heats_pq.1 / g).clamp(1, 255) as u8,
        noul_bps,
        0x0000_0062,
        &trits,
    );
    let phx64_seal_hex = frame
        .as_ref()
        .map(|f| format!("0x{:016x}", f.seal_u64()))
        .unwrap_or_else(|| "0x0000000000000062".to_string());

    SystemOneVerdict {
        model,
        tier_choice,
        noul_bps,
        score_bps,
        confidence_pq: conf_pq,
        two_heats_pq: heats_pq,
        trit,
        phx64_seal_hex,
        beehive_top_seat: top_seat,
        raw_id,
    }
}

pub fn resolve_tokenlab_api_key() -> Result<String, String> {
    if let Ok(v) = env::var("AMD_TOKENLAB_API_KEY") {
        let t = v.trim();
        if !t.is_empty() {
            return Ok(t.to_string());
        }
    }
    if let Some(home) = env::var_os("HOME").map(PathBuf::from) {
        let p = home.join(".config/amd-tokenlab/api_key");
        if let Ok(raw) = fs::read_to_string(&p) {
            let t = raw.trim();
            if !t.is_empty() {
                return Ok(t.to_string());
            }
        }
    }
    Err("AMD_TOKENLAB_API_KEY / ~/.config/amd-tokenlab/api_key not configured".to_string())
}

pub fn call_tokenlab_curl(
    api_key: &str,
    method: &str,
    endpoint_path: &str,
    json_body: Option<&str>,
) -> Result<String, String> {
    let url = format!("{TOKENLAB_BASE_URL}{endpoint_path}");
    let mut child = Command::new("curl")
        .args([
            "-sS",
            "--fail-with-body",
            "--max-time",
            "60",
            "--config",
            "-",
            &url,
        ])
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
            .and_then(|_| writeln!(stdin, "header = \"Authorization: Bearer {api_key}\""))
            .and_then(|_| writeln!(stdin, "header = \"Content-Type: application/json\""))
            .and_then(|_| {
                if let Some(b) = json_body {
                    let esc = b.replace('\\', "\\\\").replace('"', "\\\"");
                    writeln!(stdin, "data-raw = \"{esc}\"")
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
        return Err(format!(
            "Token Lab HTTP failed ({:?}): {}",
            out.status.code(),
            stdout.chars().take(240).collect::<String>()
        ));
    }
    Ok(stdout)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn catalog_covers_all_10_amd_tokenlab_models() {
        assert_eq!(TOKENLAB_MODELS.len(), 10);
        assert!(TOKENLAB_MODELS.iter().any(|m| m.id == "d3-flash"));
        assert!(TOKENLAB_MODELS.iter().any(|m| m.id == "Clef"));
        assert!(TOKENLAB_MODELS.iter().any(|m| m.id == "DeepSeek-V4.1-Flash"));
        assert!(TOKENLAB_MODELS.iter().any(|m| m.id == "Qwen3.8-27B"));
    }

    #[test]
    fn zero_float_systemone_projection_maps_decimals_to_pq_and_phx64() {
        assert_eq!(parse_decimal_bps_zero_float("0.9990925"), 9991);
        assert_eq!(parse_decimal_bps_zero_float("0.7292627"), 7293);
        let sample = r#"{"answers":{"tier":{"choice":"Hardware","confidence":0.5427},"printable":{"noul":0.9990925},"salience":{"score":0.7292627}},"model":"d3-flash","id":"decision-test"}"#;
        let mut router = BeehiveDyadRouter::from_root(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
        let v = project_systemone_response_zero_float(sample, "d3-flash", "M4ND4L0R4 optical LoRA", &mut router);
        assert_eq!(v.tier_choice, "Hardware");
        assert_eq!(v.noul_bps, 9991);
        assert_eq!(v.score_bps, 7293);
        assert_eq!(v.trit, PhxTrit::Pos);
        assert_eq!(v.two_heats_pq, (11, 1));
        assert!(v.phx64_seal_hex.ends_with("62") || v.phx64_seal_hex.starts_with("0x62"));
    }
}
