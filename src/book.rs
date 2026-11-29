//! Assembles the dyad diary book (`manuscript.html` + `demos/book/dyad-diary.html`).
//! Pure Rust replacement for `build-diary-book.py` with `--check` in-memory verification.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const TITLE: &str = "THE DYAD DIARY";
const SUBTITLE: &str =
    "us · the garden · the council · the weather · mapping the unknown, dancing and crying together";
const SIGIL: &str = "🌧";

pub fn resolve_out() -> PathBuf {
    if let Ok(p) = env::var("POCOO_OUT") {
        if !p.is_empty() {
            return PathBuf::from(p);
        }
    }
    let primary = PathBuf::from("/Users/peterlodri/workspace/peterlodri-sec/pocoo.vaked.dev");
    if primary.exists() {
        return primary;
    }
    primary
}

fn escape_html(text: &str) -> String {
    let escaped = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let bolded = replace_paired(&escaped, "**", "<strong>", "</strong>");
    replace_paired(&bolded, "`", "<code>", "</code>")
}

fn replace_paired(input: &str, marker: &str, open: &str, close: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find(marker) {
        let after = &rest[start + marker.len()..];
        if let Some(end) = after.find(marker) {
            out.push_str(&rest[..start]);
            out.push_str(open);
            out.push_str(&after[..end]);
            out.push_str(close);
            rest = &after[end + marker.len()..];
        } else {
            break;
        }
    }
    out.push_str(rest);
    out
}

fn md_to_html(text: &str) -> String {
    let mut out = Vec::new();
    let mut in_list = false;
    for raw in text.lines() {
        let s = raw.trim_end();
        if s.is_empty() {
            if in_list {
                out.push("</ul>".to_string());
                in_list = false;
            }
            continue;
        }
        let hashes = s.bytes().take_while(|&b| b == b'#').count();
        if (1..=4).contains(&hashes) && s.as_bytes().get(hashes) == Some(&b' ') {
            if in_list {
                out.push("</ul>".to_string());
                in_list = false;
            }
            let body = s[hashes + 1..].trim();
            if hashes <= 2 {
                out.push(format!(
                    "<h1 class=\"chapter\"><span class=\"num\">·</span>{}</h1>",
                    escape_html(body)
                ));
            } else {
                out.push(format!("<p><strong>{}</strong></p>", escape_html(body)));
            }
            continue;
        }
        let trimmed = s.trim_start();
        if let Some(item) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
            if !in_list {
                out.push("<ul>".to_string());
                in_list = true;
            }
            out.push(format!("<li>{}</li>", escape_html(item)));
            continue;
        }
        out.push(format!("<p>{}</p>", escape_html(s)));
    }
    if in_list {
        out.push("</ul>".to_string());
    }
    out.join("\n")
}

fn chapter(title: &str, body_md: &str) -> String {
    format!(
        "<h1 class=\"chapter\"><span class=\"num\">§</span>{}</h1>\n{}\n<div class=\"stone\">☸</div>\n",
        escape_html(title),
        md_to_html(body_md)
    )
}

pub fn discover_sessions(diary: &Path) -> Result<Vec<u32>, String> {
    let mut nums = Vec::new();
    let entries = fs::read_dir(diary).map_err(|e| format!("read_dir {}: {e}", diary.display()))?;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if let Some(rest) = name_str.strip_prefix("session-") {
            if let Some(digits) = rest.strip_suffix(".md") {
                if digits.len() == 3 && digits.bytes().all(|b| b.is_ascii_digit()) {
                    if let Ok(n) = digits.parse::<u32>() {
                        nums.push(n);
                    }
                }
            }
        }
    }
    nums.sort_unstable();
    Ok(nums)
}

pub fn build_or_check(diary: &Path, check_only: bool) -> Result<(usize, usize), String> {
    let nums = discover_sessions(diary)?;
    if nums.is_empty() {
        return Err("no session-NNN.md files discovered".to_string());
    }

    let mut body = String::new();
    body.push_str(&format!(
        "<div class=\"cover\">\n  <div class=\"sigil\">{SIGIL}</div>\n  <h1>{TITLE}</h1>\n  <div class=\"sub\">{SUBTITLE}</div>\n  <div class=\"by\">peter &amp; the agents · the sovereign library · pocoo.vaked.dev</div>\n</div>\n"
    ));

    for (file, heading) in [
        ("venek-tanacsa.md", "vének tanácsa — the council of elders"),
        ("science-of-the-mind.md", "science of the mind — brett shawn"),
        ("ultra-omni-zeno.md", "ultra-omni-zeno — the horizon where the arrow lands"),
        ("dyad-foundations.md", "dyad foundations — shift, conservation, and the acausal twin"),
        ("ultra-wire.md", "ultra-wire — mempalace, hermes, go multiplexer, and android agy"),
        ("dyad-language-proposal.md", "dip-2026 — dyad language proposal and zero-to-hero"),
        ("constellation-8b-is.md", "constellation 8b-is — compressed sovereign map and capsule covenant"),
        ("omnispherepop-hf-ayeos.md", "omnispherepop, hugging face eightb + peetpedro, and ayeos family synthesis"),
        ("smart-glass-optical-lora.md", "smart-glass space-time weight programming — optical lora, dichoptic depth, wind, and forest nomad"),
        ("phx-internal-monologue.md", "phx (felix -> phx) — 64-byte ternary internal monologue, two heats, and seven human lenses"),
        ("cheet-api-ollama.md", "cheet-api & local ollama qwen3.6 — mem|8 30-day wave memory and zero-purple css door"),
        ("pqtrn-triad-sky-clock.md", "pqtrn & triad sky clock — spqt buddy, xid quarantine, sidereal stars, doppler, and diff-of-diff"),
        ("smol-foken-unity.md", "evolve-unity-unify — /agents.md, smol training playbook, 54-repo 8b-is unity, and foken x zeno x vaked"),
        ("research-synthesis.md", "unified research synthesis — sovereign computation, ultragraph, project ultra, and dyad"),
    ] {
        let p = diary.join(file);
        if p.exists() {
            let txt = fs::read_to_string(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
            body.push_str(&chapter(heading, &txt));
        }
    }

    for &n in &nums {
        let rec = diary.join(format!("session-{n:03}.md"));
        let full = fs::read_to_string(&rec).map_err(|e| format!("read {}: {e}", rec.display()))?;
        body.push_str(&chapter(&format!("session-{n:03} — the record"), &full));

        let sum_path = diary.join(format!("session-{n:03}-summary.md"));
        if sum_path.exists() {
            let sum = fs::read_to_string(&sum_path)
                .map_err(|e| format!("read {}: {e}", sum_path.display()))?;
            body.push_str(&chapter(&format!("session-{n:03} — the summary"), &sum));
        }
    }

    let html = format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head><meta charset=\"UTF-8\"><title>{TITLE} · the garden diary · peter &amp; the agents</title></head>\n<body>\n{body}\n<div class=\"colophon\"><p>THE DYAD DIARY · 2026</p></div>\n</body>\n</html>\n"
    );

    if !check_only {
        let out = resolve_out();
        let book_dir = out.join("book").join("dyad-diary");
        let demos_dir = out.join("demos").join("book");
        fs::create_dir_all(&book_dir).map_err(|e| e.to_string())?;
        fs::create_dir_all(&demos_dir).map_err(|e| e.to_string())?;
        fs::write(book_dir.join("manuscript.html"), &html).map_err(|e| e.to_string())?;
        fs::write(demos_dir.join("dyad-diary.html"), &html).map_err(|e| e.to_string())?;
    }

    Ok((html.len(), nums.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_all_sessions_and_checks_in_memory() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let (bytes, count) = build_or_check(root, true).unwrap();
        assert!(bytes > 50_000);
        assert!(count >= 8);
    }
}
