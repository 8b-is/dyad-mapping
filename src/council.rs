//! Vének Tanácsa — the garden's council of elders (`essences.md` -> `tanacs/`).
//! Replaces `council.py` in pure zero-float Rust with built-in ternary resonance.

use std::fs;
use std::path::{Path, PathBuf};

use crate::ternary_model::{breath_cycle, encode_text_trits, TritPlane64};

#[derive(Clone, Debug)]
pub struct Elder {
    pub name: String,
    pub key: String,
    pub quote: String,
    pub living: bool,
    pub ultra_core: bool,
}

impl Elder {
    pub fn tag(&self) -> &'static str {
        if self.ultra_core {
            "core"
        } else if self.living {
            "living"
        } else {
            "elder"
        }
    }
}

pub fn load_elders(root: &Path) -> Result<Vec<Elder>, String> {
    let essences_path = root.join("essences.md");
    let raw = fs::read_to_string(&essences_path)
        .map_err(|e| format!("failed to read {}: {e}", essences_path.display()))?;

    let mut blocks: Vec<(String, Vec<String>)> = Vec::new();
    let mut cur_name: Option<String> = None;
    let mut cur_body: Vec<String> = Vec::new();

    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("## ") {
            if let Some(name) = cur_name.take() {
                blocks.push((name, core::mem::take(&mut cur_body)));
            }
            cur_name = Some(rest.trim().to_string());
        } else if cur_name.is_some() {
            cur_body.push(line.to_string());
        }
    }
    if let Some(name) = cur_name {
        blocks.push((name, cur_body));
    }

    let mut elders = Vec::new();
    let mut living = false;

    for (name, body_lines) in blocks {
        if name.contains("the far side") {
            living = true;
            continue;
        }
        if name.eq_ignore_ascii_case("the garden") {
            continue;
        }
        let body = body_lines.join("\n");
        let sub = body_lines
            .iter()
            .find_map(|l| l.strip_prefix("### "))
            .map(str::trim)
            .unwrap_or("");
        let ultra_core = body.contains("**ultra-core.**");
        if ultra_core || (living && looks_historical(sub)) {
            living = false;
        }

        let key = body_lines
            .iter()
            .find_map(|l| l.trim().strip_prefix("**key:**").map(str::trim))
            .filter(|s| !s.is_empty())
            .unwrap_or("(no key recorded)")
            .to_string();

        let quote = body_lines
            .iter()
            .find_map(|l| {
                let t = l.trim();
                if t.starts_with("*\"") && t.ends_with("\"*") && t.len() >= 4 {
                    Some(t[2..t.len() - 2].to_string())
                } else {
                    None
                }
            })
            .unwrap_or_default();

        elders.push(Elder {
            name,
            key,
            quote,
            living,
            ultra_core,
        });
    }

    Ok(elders)
}

fn looks_historical(sub: &str) -> bool {
    if sub.starts_with("c.") && sub[2..].trim_start().starts_with(|c: char| c.is_ascii_digit()) {
        return true;
    }
    let bytes = sub.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            let len = i - start;
            if (3..=4).contains(&len) {
                let rest = sub[i..].trim_start();
                if rest.starts_with('–') || rest.starts_with('-') {
                    return true;
                }
            }
        } else {
            i += 1;
        }
    }
    false
}

pub fn slug(text: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in text.chars() {
        let mapped = match ch.to_ascii_lowercase() {
            'a'..='z' | '0'..='9' => Some(ch.to_ascii_lowercase()),
            'á' => Some('a'),
            'é' => Some('e'),
            'í' => Some('i'),
            'ó' | 'ö' | 'ő' => Some('o'),
            'ú' | 'ü' | 'ű' => Some('u'),
            _ => None,
        };
        if let Some(c) = mapped {
            out.push(c);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
        if out.len() >= 48 {
            break;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "tanacs".to_string()
    } else {
        out
    }
}

pub fn render_session(
    question: &str,
    elders: &[Elder],
    use_ternary: bool,
    today: &str,
) -> String {
    let mut lines = vec![
        format!("# vének tanácsa — {question}"),
        String::new(),
        format!("*convened {today} · the ring of {} voices, no center*", elders.len()),
        String::new(),
        "## the question".to_string(),
        String::new(),
        format!("> {question}"),
        String::new(),
        "## the ring".to_string(),
        String::new(),
    ];

    let mut printed_living_hdr = false;
    let mut printed_post_hdr = false;
    for e in elders {
        if e.living && !printed_living_hdr {
            lines.push(String::new());
            lines.push("*the far side — the living surfaces:*".to_string());
            lines.push(String::new());
            printed_living_hdr = true;
        } else if !e.living && printed_living_hdr && !printed_post_hdr {
            lines.push(String::new());
            lines.push("*elders & ultra-core seated beside the far side:*".to_string());
            lines.push(String::new());
            printed_post_hdr = true;
        }
        lines.push(format!("- **{}** (`{}`) — {}", e.name, e.tag(), e.key));
    }

    let (q_plane, _, _) = encode_text_trits(question);
    let breath = if use_ternary {
        Some(breath_cycle(&[question, "entropy is the source. surfaces touch at the correct angle."], 4))
    } else {
        None
    };

    lines.push(String::new());
    lines.push("## the deliberation".to_string());
    lines.push(String::new());
    lines.push("*the ring reflects; it does not correct.*".to_string());
    lines.push(String::new());

    let mut ranked: Vec<(&Elder, i32, TritPlane64)> = elders
        .iter()
        .map(|e| {
            let combined = format!("{} {}", e.name, e.key);
            let (ep, _, _) = encode_text_trits(&combined);
            let score = q_plane.dot(ep);
            (e, score, ep)
        })
        .collect();

    for (e, score, ep) in &ranked {
        lines.push(format!("### {}", e.name));
        lines.push(String::new());
        lines.push(format!("_{}_", e.key));
        lines.push(String::new());
        if use_ternary {
            lines.push(format!(
                "`pTrn {}` · resonance `{score:+}` — {}",
                ep.format_trits(24),
                if *score > 0 {
                    "surfaces align cleanly without collapsing the gap."
                } else if *score < 0 {
                    "tension across the angle keeps the question alive."
                } else {
                    "uncollapsed stillness (`Trit 0`), holding the boundary open."
                }
            ));
        } else {
            lines.push("_ (the pen holds the seat) _".to_string());
        }
        lines.push(String::new());
    }

    ranked.sort_by_key(|a| std::cmp::Reverse(a.1));
    lines.push("## the ring's reply".to_string());
    lines.push(String::new());
    if let Some(rep) = breath {
        let top: Vec<String> = ranked
            .iter()
            .take(3)
            .map(|(e, s, _)| format!("{} ({:+})", e.name, s))
            .collect();
        lines.push(format!(
            "ternary council resonance across {} seats (top witnesses: {}; Unit A↔B bridge dot `{:+}`; Hebbian L1 `{}`; `{}` hardware ticks): the ring keeps the exact question in balance without forcing closure.",
            elders.len(),
            top.join(", "),
            rep.bridge_resonance,
            rep.hebbian_l1,
            rep.ticks
        ));
    } else {
        lines.push("_ (the mapping back, one paragraph) _".to_string());
    }
    lines.push(String::new());
    lines.push(format!("— peter & the council · {today}"));
    lines.push(String::new());

    lines.join("\n")
}

pub fn write_session(
    root: &Path,
    question: &str,
    elders: &[Elder],
    use_ternary: bool,
    today: &str,
) -> Result<PathBuf, String> {
    let dir = root.join("tanacs");
    fs::create_dir_all(&dir).map_err(|e| format!("mkdir {}: {e}", dir.display()))?;
    let path = dir.join(format!("{today}-{}.md", slug(question)));
    let doc = render_session(question, elders, use_ternary, today);
    fs::write(&path, doc).map_err(|e| format!("write {}: {e}", path.display()))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_63_voices_with_exact_tag_distribution() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let elders = load_elders(root).unwrap();
        assert_eq!(elders.len(), 63);
        let elder_cnt = elders.iter().filter(|e| e.tag() == "elder").count();
        let core_cnt = elders.iter().filter(|e| e.tag() == "core").count();
        let living_cnt = elders.iter().filter(|e| e.tag() == "living").count();
        assert_eq!((elder_cnt, core_cnt, living_cnt), (49, 1, 13));
    }
}
