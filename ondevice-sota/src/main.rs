use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use candle_core::quantized::gguf_file;
use candle_core::{Device, IndexOp, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::quantized_llama::ModelWeights as QuantizedLlama;
use candle_transformers::models::quantized_qwen2::ModelWeights as QuantizedQwen2;
use candle_transformers::models::whisper::{self, audio, model::Whisper, Config as WhisperConfig};
use serde::{Deserialize, Serialize};
use tokenizers::Tokenizer;

enum LlmBackend {
    Llama(QuantizedLlama),
    Qwen2(QuantizedQwen2),
}

impl LlmBackend {
    fn clear_kv_cache(&mut self) {
        match self {
            Self::Llama(m) => m.clear_kv_cache(),
            Self::Qwen2(m) => m.clear_kv_cache(),
        }
    }

    fn forward(&mut self, x: &Tensor, index_pos: usize) -> candle_core::Result<Tensor> {
        match self {
            Self::Llama(m) => m.forward(x, index_pos),
            Self::Qwen2(m) => m.forward(x, index_pos),
        }
    }
}

struct LlamaEngine {
    backend: LlmBackend,
    is_qwen2: bool,
    tokenizer: Tokenizer,
    eot_id: u32,
    eos_id: u32,
    model_label: String,
}

impl LlamaEngine {
    fn load(gguf_path: &Path, tok_path: &Path) -> Result<Self, String> {
        let f = File::open(gguf_path)
            .map_err(|e| format!("open gguf {}: {e}", gguf_path.display()))?;
        let mut reader = BufReader::new(f);
        let ct = gguf_file::Content::read(&mut reader)
            .map_err(|e| format!("read gguf header: {e}"))?;
        let arch_dbg = ct
            .metadata
            .get("general.architecture")
            .map(|v| format!("{v:?}").to_ascii_lowercase())
            .unwrap_or_default();
        let is_qwen2 = arch_dbg.contains("qwen");
        let (backend, model_label) = if is_qwen2 {
            let w = QuantizedQwen2::from_gguf(ct, &mut reader, &Device::Cpu)
                .map_err(|e| format!("load quantized qwen2: {e}"))?;
            (LlmBackend::Qwen2(w), String::from("Qwen2.5-1.5B-Instruct Q4_K_M"))
        } else {
            let w = QuantizedLlama::from_gguf(ct, &mut reader, &Device::Cpu)
                .map_err(|e| format!("load quantized llama: {e}"))?;
            (LlmBackend::Llama(w), String::from("foundation64k-v5 (Llama-3.2-1.2B Q4_K_M)"))
        };

        let tokenizer = Tokenizer::from_file(tok_path)
            .map_err(|e| format!("load tokenizer {}: {e}", tok_path.display()))?;
        let (eot_id, eos_id) = if is_qwen2 {
            (
                tokenizer.token_to_id("<|im_end|>").unwrap_or(151645),
                tokenizer.token_to_id("<|endoftext|>").unwrap_or(151643),
            )
        } else {
            (
                tokenizer.token_to_id("<|eot_id|>").unwrap_or(128009),
                tokenizer.token_to_id("<|end_of_text|>").unwrap_or(128001),
            )
        };
        Ok(Self {
            backend,
            is_qwen2,
            tokenizer,
            eot_id,
            eos_id,
            model_label,
        })
    }

    fn generate(
        &mut self,
        prompt: &str,
        witnesses: &[String],
        max_tokens: usize,
        steering: &LiveWeightSteering,
    ) -> Result<String, String> {
        self.backend.clear_kv_cache();
        let witness_block = if witnesses.is_empty() {
            String::from("Turing, Borges, Nagarjuna")
        } else {
            witnesses.join(", ")
        };
        let overlay_clause = if steering.essence_overlay.trim().is_empty() {
            String::new()
        } else {
            format!(" Active Essence grounding: {}.", steering.essence_overlay.trim())
        };
        let sys_instruction = format!(
            "You are AGY, a calm, friendly voice assistant grounded by {witness_block}.{overlay_clause} \
            Reply in 1 or 2 short natural spoken sentences in the exact same language as the user (Hungarian or English). \
            Output plain spoken words only: no markdown, no asterisks, no quotes, no stage directions, no hex codes."
        );
        let chat_prompt = if self.is_qwen2 {
            format!(
                "<|im_start|>system\n{sys_instruction}<|im_end|>\n\
                <|im_start|>user\n{prompt}<|im_end|>\n\
                <|im_start|>assistant\n"
            )
        } else {
            format!(
                "<|begin_of_text|><|start_header_id|>system<|end_header_id|>\n\n\
                {sys_instruction}<|eot_id|>\
                <|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|>\
                <|start_header_id|>assistant<|end_header_id|>\n\n"
            )
        };
        let enc = self
            .tokenizer
            .encode(chat_prompt, false)
            .map_err(|e| format!("encode prompt: {e}"))?;
        let prompt_tokens = enc.get_ids();
        if prompt_tokens.is_empty() {
            return Err("empty encoded prompt".into());
        }
        let input = Tensor::new(prompt_tokens, &Device::Cpu)
            .and_then(|t| t.unsqueeze(0))
            .map_err(|e| format!("prompt tensor: {e}"))?;
        let mut logits = self
            .backend
            .forward(&input, 0)
            .map_err(|e| format!("llm prefill: {e}"))?;

        let mut generated: Vec<u32> = Vec::with_capacity(max_tokens);
        let prompt_len = prompt_tokens.len();
        for step in 0..max_tokens {
            let mut logits_1d = logits
                .squeeze(0)
                .and_then(|t| t.to_vec1::<f32>())
                .map_err(|e| format!("logits to_vec1: {e}"))?;
            if !steering.logit_bias.is_empty() {
                for (&tok_id, &bias) in &steering.logit_bias {
                    if let Some(slot) = logits_1d.get_mut(tok_id as usize) {
                        *slot += bias;
                    }
                }
            }
            let next_tok = argmax_with_repeat_penalty(&logits_1d, &generated);
            if next_tok == self.eot_id || next_tok == self.eos_id {
                break;
            }
            generated.push(next_tok);
            let next_t = Tensor::new(&[next_tok], &Device::Cpu)
                .and_then(|t| t.unsqueeze(0))
                .map_err(|e| format!("step tensor: {e}"))?;
            logits = self
                .backend
                .forward(&next_t, prompt_len + step)
                .map_err(|e| format!("llm decode step {step}: {e}"))?;
        }
        let text = self
            .tokenizer
            .decode(&generated, true)
            .map_err(|e| format!("decode llm output: {e}"))?;
        Ok(clean_spoken_text(&text))
    }
}

fn clean_spoken_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_star = false;
    for ch in raw.chars() {
        if ch == '*' {
            in_star = !in_star;
            continue;
        }
        if in_star {
            continue;
        }
        match ch {
            '"' | '`' | '#' | '_' | '“' | '”' | '«' | '»' => {}
            '\n' | '\r' | '\t' => out.push(' '),
            _ => out.push(ch),
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn argmax_with_repeat_penalty(logits: &[f32], recent: &[u32]) -> u32 {
    let window_start = recent.len().saturating_sub(16);
    let tail = &recent[window_start..];
    let mut best_id = 0u32;
    let mut best_val = f32::NEG_INFINITY;
    for (idx, &v) in logits.iter().enumerate() {
        let id = idx as u32;
        let adjusted = if tail.contains(&id) {
            if v > 0.0 {
                v / 1.12
            } else {
                v * 1.12
            }
        } else {
            v
        };
        if adjusted > best_val {
            best_val = adjusted;
            best_id = id;
        }
    }
    best_id
}

fn softmax_prob_at(logits: &[f32], target_idx: usize) -> f32 {
    if target_idx >= logits.len() || logits.is_empty() {
        return 0.0;
    }
    let max_v = logits
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);
    let mut sum_exp = 0.0f64;
    for &v in logits {
        sum_exp += ((v - max_v) as f64).exp();
    }
    if sum_exp <= 0.0 {
        return 0.0;
    }
    (((logits[target_idx] - max_v) as f64).exp() / sum_exp) as f32
}

fn is_whisper_hallucination(text: &str) -> bool {
    let lower = text.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return true;
    }
    let trimmed = lower.trim_matches(|c: char| !c.is_alphanumeric());
    matches!(
        trimmed,
        "thank you"
            | "thanks for watching"
            | "thank you for watching"
            | "you"
            | "bye"
            | "mbc"
            | "blank_audio"
    ) || lower.contains("subtitles by")
        || lower.contains("amara.org")
}

struct WhisperEngine {
    model: Whisper,
    config: WhisperConfig,
    tokenizer: Tokenizer,
    mel_filters: Vec<f32>,
    sot_id: u32,
    transcribe_id: u32,
    no_timestamps_id: u32,
    eot_id: u32,
    no_speech_id: Option<u32>,
    en_id: u32,
    hu_id: u32,
    model_label: String,
}

impl WhisperEngine {
    fn load(dir: &Path) -> Result<Self, String> {
        let cfg_bytes =
            std::fs::read(dir.join("config.json")).map_err(|e| format!("whisper config: {e}"))?;
        let config: WhisperConfig = serde_json::from_slice(&cfg_bytes)
            .map_err(|e| format!("parse whisper config: {e}"))?;
        let tokenizer = Tokenizer::from_file(dir.join("tokenizer.json"))
            .map_err(|e| format!("whisper tokenizer: {e}"))?;
        let mel_raw = std::fs::read(dir.join("melfilters.bytes"))
            .map_err(|e| format!("melfilters.bytes: {e}"))?;
        let mut mel_filters = Vec::with_capacity(mel_raw.len() / 4);
        for chunk in mel_raw.chunks_exact(4) {
            mel_filters.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
        }
        let weights_path = dir.join("model.safetensors");
        let vb = unsafe {
            VarBuilder::from_mmaped_safetensors(&[weights_path], whisper::DTYPE, &Device::Cpu)
        }
        .map_err(|e| format!("whisper safetensors: {e}"))?;
        let model =
            Whisper::load(&vb, config.clone()).map_err(|e| format!("whisper load: {e}"))?;
        let sot_id = tokenizer
            .token_to_id(whisper::SOT_TOKEN)
            .ok_or("missing <|startoftranscript|>")?;
        let transcribe_id = tokenizer
            .token_to_id(whisper::TRANSCRIBE_TOKEN)
            .ok_or("missing <|transcribe|>")?;
        let no_timestamps_id = tokenizer
            .token_to_id(whisper::NO_TIMESTAMPS_TOKEN)
            .ok_or("missing <|notimestamps|>")?;
        let eot_id = tokenizer
            .token_to_id(whisper::EOT_TOKEN)
            .ok_or("missing <|endoftext|>")?;
        let no_speech_id = whisper::NO_SPEECH_TOKENS
            .iter()
            .find_map(|tok| tokenizer.token_to_id(tok));
        let en_id = tokenizer.token_to_id("<|en|>").unwrap_or(50259);
        let hu_id = tokenizer.token_to_id("<|hu|>").unwrap_or(50286);
        let dir_name = dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("whisper");
        let model_label = if dir_name.contains("small") || config.d_model >= 768 {
            String::from("openai/whisper-small")
        } else if config.d_model >= 512 {
            String::from("openai/whisper-base")
        } else {
            String::from("openai/whisper-tiny")
        };
        Ok(Self {
            model,
            config,
            tokenizer,
            mel_filters,
            sot_id,
            transcribe_id,
            no_timestamps_id,
            eot_id,
            no_speech_id,
            en_id,
            hu_id,
            model_label,
        })
    }

    fn transcribe_pcm16_16k(
        &mut self,
        pcm_bytes: &[u8],
        lang_hint: Option<&str>,
    ) -> Result<String, String> {
        if pcm_bytes.len() < 320 {
            return Ok(String::new());
        }
        let count = (pcm_bytes.len() / 2).min(whisper::N_SAMPLES);
        let mut raw_samples = Vec::with_capacity(count);
        let mut sum = 0.0f64;
        for pair in pcm_bytes.chunks_exact(2).take(whisper::N_SAMPLES) {
            let v = i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32768.0;
            sum += v as f64;
            raw_samples.push(v);
        }
        let mean = (sum / raw_samples.len().max(1) as f64) as f32;
        let mut max_abs = 0.0f32;
        let mut sq_sum = 0.0f64;
        for s in raw_samples.iter_mut() {
            *s -= mean;
            let a = s.abs();
            if a > max_abs {
                max_abs = a;
            }
            sq_sum += (*s as f64) * (*s as f64);
        }
        let rms = (sq_sum / raw_samples.len().max(1) as f64).sqrt() as f32;
        if max_abs < 0.0025 || rms < 0.0008 {
            return Ok(String::new());
        }

        // Software AGC boosts quiet far-field phone mic captures up to crisp speech amplitude.
        let gain = if max_abs < 0.85 {
            (0.85 / max_abs).clamp(1.0, 32.0)
        } else {
            1.0
        };
        let samples: Vec<f32> = raw_samples
            .into_iter()
            .map(|s| (s * gain).clamp(-1.0, 1.0))
            .collect();

        let mel_vec = audio::pcm_to_mel(&self.config, &samples, &self.mel_filters);
        let n_mels = self.config.num_mel_bins;
        let total_frames = mel_vec.len() / n_mels;
        let frames = total_frames.min(whisper::N_FRAMES);
        let mel = Tensor::from_vec(mel_vec, (1, n_mels, total_frames), &Device::Cpu)
            .and_then(|t| t.narrow(2, 0, frames))
            .map_err(|e| format!("mel tensor: {e}"))?;

        self.model.reset_kv_cache();
        let audio_features = self
            .model
            .encoder
            .forward(&mel, true)
            .map_err(|e| format!("whisper encode: {e}"))?;

        let lang_id = match lang_hint {
            Some(l) if l.starts_with("hu") => self.hu_id,
            Some(l) if l.starts_with("en") => self.en_id,
            _ => {
                let probe_t = Tensor::new(&[self.sot_id], &Device::Cpu)
                    .and_then(|t| t.unsqueeze(0))
                    .map_err(|e| format!("lang probe tensor: {e}"))?;
                let hs = self
                    .model
                    .decoder
                    .forward(&probe_t, &audio_features, true)
                    .map_err(|e| format!("lang probe forward: {e}"))?;
                let logits = self
                    .model
                    .decoder
                    .final_linear(&hs)
                    .and_then(|t| t.i((0, 0, ..)))
                    .and_then(|t| t.to_vec1::<f32>())
                    .map_err(|e| format!("lang probe logits: {e}"))?;
                self.model.reset_kv_cache();
                if let Some(ns_id) = self.no_speech_id {
                    let ns_prob = softmax_prob_at(&logits, ns_id as usize);
                    if ns_prob > 0.80 && rms < 0.015 {
                        return Ok(String::new());
                    }
                }
                if logits.get(self.hu_id as usize).copied().unwrap_or(-99.0)
                    > logits.get(self.en_id as usize).copied().unwrap_or(-99.0)
                {
                    self.hu_id
                } else {
                    self.en_id
                }
            }
        };

        let mut tokens = vec![self.sot_id, lang_id, self.transcribe_id, self.no_timestamps_id];
        let mut text_tokens = Vec::new();
        for step in 0..80 {
            let flush = step == 0;
            let t_in = Tensor::new(tokens.as_slice(), &Device::Cpu)
                .and_then(|t| t.unsqueeze(0))
                .map_err(|e| format!("decoder tensor: {e}"))?;
            let hs = self
                .model
                .decoder
                .forward(&t_in, &audio_features, flush)
                .map_err(|e| format!("decoder forward: {e}"))?;
            if step == 0 {
                if let Some(ns_id) = self.no_speech_id {
                    let first_logits = self
                        .model
                        .decoder
                        .final_linear(&hs.i((.., ..1, ..)).map_err(|e| format!("slice0: {e}"))?)
                        .and_then(|t| t.i((0, 0, ..)))
                        .and_then(|t| t.to_vec1::<f32>())
                        .map_err(|e| format!("ns logits: {e}"))?;
                    let ns_prob = softmax_prob_at(&first_logits, ns_id as usize);
                    if ns_prob > 0.80 && rms < 0.015 {
                        return Ok(String::new());
                    }
                }
            }
            let (_, seq_len, _) = hs.dims3().map_err(|e| format!("hs dims: {e}"))?;
            let mut logits = self
                .model
                .decoder
                .final_linear(&hs.i((.., seq_len - 1.., ..)).map_err(|e| format!("slice: {e}"))?)
                .and_then(|t| t.i((0, 0, ..)))
                .and_then(|t| t.to_vec1::<f32>())
                .map_err(|e| format!("decoder logits: {e}"))?;
            for &sup in &self.config.suppress_tokens {
                if let Some(slot) = logits.get_mut(sup as usize) {
                    *slot = f32::NEG_INFINITY;
                }
            }
            for slot in logits.iter_mut().skip(self.no_timestamps_id as usize) {
                *slot = f32::NEG_INFINITY;
            }
            let next_id = argmax_with_repeat_penalty(&logits, &text_tokens);
            if next_id == self.eot_id {
                break;
            }
            tokens.push(next_id);
            text_tokens.push(next_id);
        }
        let text = self
            .tokenizer
            .decode(&text_tokens, true)
            .map_err(|e| format!("whisper decode: {e}"))?;
        let trimmed = text.trim();
        if rms < 0.006 && is_whisper_hallucination(trimmed) {
            return Ok(String::new());
        }
        Ok(trimmed.to_string())
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct LiveWeightSteering {
    logit_bias: HashMap<u32, f32>,
    boost_terms: Vec<String>,
    suppress_terms: Vec<String>,
    essence_overlay: String,
    program_epoch: u64,
}

#[derive(Default)]
struct EngineState {
    llama: Option<LlamaEngine>,
    whisper: Option<WhisperEngine>,
    llama_name: String,
    whisper_name: String,
    steering: LiveWeightSteering,
    weights_state_path: Option<PathBuf>,
}

#[derive(Deserialize)]
struct GenerateReq {
    prompt: String,
    #[serde(default)]
    witnesses: Vec<String>,
    #[serde(default)]
    max_tokens: Option<usize>,
}

fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    T: Default + serde::Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    let opt = Option::deserialize(deserializer)?;
    Ok(opt.unwrap_or_default())
}

#[derive(Deserialize)]
struct SteerWeightsReq {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    boost_terms: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    suppress_terms: Vec<String>,
    #[serde(default)]
    essence_overlay: Option<String>,
    #[serde(default)]
    alpha: Option<f32>,
    #[serde(default)]
    reset: Option<bool>,
}

#[derive(Serialize)]
struct GenerateResp {
    ok: bool,
    reply: String,
    model: String,
    latency_ms: u128,
}

#[derive(Serialize)]
struct TranscribeResp {
    ok: bool,
    text: String,
    model: String,
    latency_ms: u128,
}

struct CliArgs {
    listen: String,
    llama_gguf: Option<PathBuf>,
    llama_tok: Option<PathBuf>,
    whisper_dir: Option<PathBuf>,
    weights_state: Option<PathBuf>,
    max_tokens: usize,
    self_test: bool,
}

fn parse_args() -> CliArgs {
    let mut args = std::env::args().skip(1);
    let mut out = CliArgs {
        listen: String::from("127.0.0.1:9121"),
        llama_gguf: None,
        llama_tok: None,
        whisper_dir: None,
        weights_state: None,
        max_tokens: 72,
        self_test: false,
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--listen" => {
                if let Some(v) = args.next() {
                    out.listen = v;
                }
            }
            "--llama-gguf" => {
                out.llama_gguf = args.next().map(PathBuf::from);
            }
            "--llama-tok" => {
                out.llama_tok = args.next().map(PathBuf::from);
            }
            "--whisper-dir" => {
                out.whisper_dir = args.next().map(PathBuf::from);
            }
            "--weights-state" => {
                out.weights_state = args.next().map(PathBuf::from);
            }
            "--max-tokens" => {
                if let Some(v) = args.next() {
                    if let Ok(n) = v.parse::<usize>() {
                        out.max_tokens = n.clamp(8, 256);
                    }
                }
            }
            "--self-test" => {
                out.self_test = true;
            }
            _ => {}
        }
    }
    out
}

fn read_http_request(stream: &mut TcpStream) -> Option<(String, String, HashMap<String, String>, Vec<u8>)> {
    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 4096];
    let header_end;
    loop {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            header_end = pos + 4;
            break;
        }
        if buf.len() > 65536 {
            return None;
        }
    }
    let header_str = String::from_utf8_lossy(&buf[..header_end - 4]);
    let mut lines = header_str.split("\r\n");
    let req_line = lines.next()?;
    let mut parts = req_line.split_whitespace();
    let method = parts.next()?.to_string();
    let target = parts.next()?.to_string();
    let mut headers = HashMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    let content_len = headers
        .get("content-length")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0)
        .min(16 * 1024 * 1024);
    let mut body = buf[header_end..].to_vec();
    while body.len() < content_len {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&tmp[..n]);
    }
    body.truncate(content_len);
    Some((method, target, headers, body))
}

fn write_json_response(stream: &mut TcpStream, status: u16, reason: &str, json_body: &str) {
    let hdr = format!(
        "HTTP/1.1 {status} {reason}\r\n\
         Content-Type: application/json\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\r\n",
        json_body.len()
    );
    let _ = stream.write_all(hdr.as_bytes());
    let _ = stream.write_all(json_body.as_bytes());
    let _ = stream.flush();
}

fn query_param(target: &str, key: &str) -> Option<String> {
    let (_, q) = target.split_once('?')?;
    for pair in q.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return Some(v.to_string());
            }
        }
    }
    None
}

fn handle_client(
    mut stream: TcpStream,
    state: Arc<Mutex<EngineState>>,
    default_max_tokens: usize,
) {
    let Some((method, target, _headers, body)) = read_http_request(&mut stream) else {
        return;
    };
    let path = target.split('?').next().unwrap_or(&target);
    match (method.as_str(), path) {
        ("GET", "/health") => {
            let st = state.lock().unwrap();
            let resp = serde_json::json!({
                "ok": true,
                "service": "agy-sota-edge",
                "version": "0.8.0",
                "llama_loaded": st.llama.is_some(),
                "whisper_loaded": st.whisper.is_some(),
                "llama_model": st.llama_name,
                "whisper_model": st.whisper_name,
                "weight_program_epoch": st.steering.program_epoch,
                "biased_tokens": st.steering.logit_bias.len(),
            });
            write_json_response(&mut stream, 200, "OK", &resp.to_string());
        }
        ("GET", "/v1/weights/state") => {
            let st = state.lock().unwrap();
            let resp = serde_json::json!({
                "ok": true,
                "service": "agy-sota-edge",
                "version": "0.8.0",
                "program_epoch": st.steering.program_epoch,
                "biased_token_count": st.steering.logit_bias.len(),
                "boost_terms": st.steering.boost_terms,
                "suppress_terms": st.steering.suppress_terms,
                "essence_overlay": st.steering.essence_overlay,
                "llama_model": st.llama_name,
                "whisper_model": st.whisper_name,
            });
            write_json_response(&mut stream, 200, "OK", &resp.to_string());
        }
        ("POST", "/v1/weights/steer") => {
            let req: SteerWeightsReq = match serde_json::from_slice(&body) {
                Ok(r) => r,
                Err(e) => {
                    let msg = serde_json::json!({"ok": false, "error": format!("bad json: {e}")});
                    write_json_response(&mut stream, 400, "Bad Request", &msg.to_string());
                    return;
                }
            };
            let mut st = state.lock().unwrap();
            if req.reset == Some(true) {
                st.steering.logit_bias.clear();
                st.steering.boost_terms.clear();
                st.steering.suppress_terms.clear();
                st.steering.essence_overlay.clear();
            }
            let alpha = req.alpha.unwrap_or(2.2).clamp(0.1, 8.0);
            if let Some(ov) = req.essence_overlay {
                let clean = ov.trim().to_string();
                if !clean.is_empty() {
                    st.steering.essence_overlay = clean;
                }
            }
            let mut newly_biased = 0usize;
            let mut token_deltas: Vec<(u32, f32)> = Vec::new();
            if let Some(engine) = st.llama.as_ref() {
                for term in &req.boost_terms {
                    let t = term.trim();
                    if t.is_empty() {
                        continue;
                    }
                    for variant in [t.to_string(), format!(" {t}")] {
                        if let Ok(enc) = engine.tokenizer.encode(variant, false) {
                            for &tid in enc.get_ids() {
                                if tid != engine.eot_id && tid != engine.eos_id {
                                    token_deltas.push((tid, alpha));
                                }
                            }
                        }
                    }
                }
                for term in &req.suppress_terms {
                    let t = term.trim();
                    if t.is_empty() {
                        continue;
                    }
                    for variant in [t.to_string(), format!(" {t}")] {
                        if let Ok(enc) = engine.tokenizer.encode(variant, false) {
                            for &tid in enc.get_ids() {
                                if tid != engine.eot_id && tid != engine.eos_id {
                                    token_deltas.push((tid, -alpha));
                                }
                            }
                        }
                    }
                }
            }
            for (tid, delta) in token_deltas {
                let entry = st.steering.logit_bias.entry(tid).or_insert(0.0);
                *entry = (*entry + delta).clamp(-8.0, 8.0);
                newly_biased += 1;
            }
            for t in req.boost_terms {
                let clean = t.trim().to_string();
                if !clean.is_empty() && !st.steering.boost_terms.contains(&clean) {
                    st.steering.boost_terms.push(clean);
                }
            }
            for t in req.suppress_terms {
                let clean = t.trim().to_string();
                if !clean.is_empty() && !st.steering.suppress_terms.contains(&clean) {
                    st.steering.suppress_terms.push(clean);
                }
            }
            st.steering.program_epoch += 1;
            if let Some(p) = st.weights_state_path.as_ref() {
                if let Ok(raw) = serde_json::to_vec_pretty(&st.steering) {
                    let _ = std::fs::write(p, raw);
                }
            }
            let resp = serde_json::json!({
                "ok": true,
                "version": "0.8.0",
                "program_epoch": st.steering.program_epoch,
                "newly_biased": newly_biased,
                "biased_token_count": st.steering.logit_bias.len(),
                "boost_terms": st.steering.boost_terms,
                "suppress_terms": st.steering.suppress_terms,
                "essence_overlay": st.steering.essence_overlay,
            });
            write_json_response(&mut stream, 200, "OK", &resp.to_string());
        }
        ("POST", "/v1/generate") => {
            let req: GenerateReq = match serde_json::from_slice(&body) {
                Ok(r) => r,
                Err(e) => {
                    let msg = serde_json::json!({"ok": false, "error": format!("bad json: {e}")});
                    write_json_response(&mut stream, 400, "Bad Request", &msg.to_string());
                    return;
                }
            };
            let t0 = Instant::now();
            let mut st = state.lock().unwrap();
            let max_toks = req.max_tokens.unwrap_or(default_max_tokens).clamp(8, 256);
            let model_name = st.llama_name.clone();
            let steering = st.steering.clone();
            match st.llama.as_mut() {
                Some(engine) => match engine.generate(&req.prompt, &req.witnesses, max_toks, &steering) {
                    Ok(reply) => {
                        let out = GenerateResp {
                            ok: true,
                            reply,
                            model: model_name,
                            latency_ms: t0.elapsed().as_millis(),
                        };
                        write_json_response(
                            &mut stream,
                            200,
                            "OK",
                            &serde_json::to_string(&out).unwrap(),
                        );
                    }
                    Err(e) => {
                        let msg = serde_json::json!({"ok": false, "error": e});
                        write_json_response(&mut stream, 500, "Internal Server Error", &msg.to_string());
                    }
                },
                None => {
                    let msg = serde_json::json!({"ok": false, "error": "llm engine not loaded"});
                    write_json_response(&mut stream, 503, "Service Unavailable", &msg.to_string());
                }
            }
        }
        ("POST", "/v1/transcribe") => {
            let lang = query_param(&target, "lang");
            let t0 = Instant::now();
            let mut st = state.lock().unwrap();
            let model_name = st.whisper_name.clone();
            match st.whisper.as_mut() {
                Some(engine) => match engine.transcribe_pcm16_16k(&body, lang.as_deref()) {
                    Ok(text) => {
                        let out = TranscribeResp {
                            ok: true,
                            text,
                            model: model_name,
                            latency_ms: t0.elapsed().as_millis(),
                        };
                        write_json_response(
                            &mut stream,
                            200,
                            "OK",
                            &serde_json::to_string(&out).unwrap(),
                        );
                    }
                    Err(e) => {
                        let msg = serde_json::json!({"ok": false, "error": e});
                        write_json_response(&mut stream, 500, "Internal Server Error", &msg.to_string());
                    }
                },
                None => {
                    let msg = serde_json::json!({"ok": false, "error": "whisper engine not loaded"});
                    write_json_response(&mut stream, 503, "Service Unavailable", &msg.to_string());
                }
            }
        }
        _ => {
            let msg = serde_json::json!({"ok": false, "error": "not found"});
            write_json_response(&mut stream, 404, "Not Found", &msg.to_string());
        }
    }
}

fn main() {
    let args = parse_args();
    let mut state = EngineState::default();
    if let Some(wpath) = args.weights_state.clone() {
        if let Ok(bytes) = std::fs::read(&wpath) {
            if let Ok(saved) = serde_json::from_slice::<LiveWeightSteering>(&bytes) {
                state.steering = saved;
            }
        }
        state.weights_state_path = Some(wpath);
    }

    if let (Some(gguf), Some(tok)) = (args.llama_gguf.as_ref(), args.llama_tok.as_ref()) {
        let t0 = Instant::now();
        match LlamaEngine::load(gguf, tok) {
            Ok(engine) => {
                eprintln!(
                    "[agy-sota-edge] loaded {} from {} in {}ms",
                    engine.model_label,
                    gguf.display(),
                    t0.elapsed().as_millis()
                );
                state.llama_name = engine.model_label.clone();
                state.llama = Some(engine);
            }
            Err(e) => {
                eprintln!("[agy-sota-edge] ERROR loading LLM: {e}");
                std::process::exit(1);
            }
        }
    }

    if let Some(wdir) = args.whisper_dir.as_ref() {
        let t0 = Instant::now();
        match WhisperEngine::load(wdir) {
            Ok(engine) => {
                eprintln!(
                    "[agy-sota-edge] loaded {} from {} in {}ms",
                    engine.model_label,
                    wdir.display(),
                    t0.elapsed().as_millis()
                );
                state.whisper_name = engine.model_label.clone();
                state.whisper = Some(engine);
            }
            Err(e) => {
                eprintln!("[agy-sota-edge] ERROR loading Whisper: {e}");
                std::process::exit(1);
            }
        }
    }

    if args.self_test {
        let t0 = Instant::now();
        let mut llm_reply = String::new();
        let steering = state.steering.clone();
        if let Some(llama) = state.llama.as_mut() {
            llm_reply = llama
                .generate(
                    "Szia AGY, say one warm sentence about GAIA-3.",
                    &[String::from("Turing"), String::from("Borges")],
                    48,
                    &steering,
                )
                .unwrap_or_else(|e| format!("ERR: {e}"));
        }
        let mut asr_text = String::new();
        if let Some(whisper) = state.whisper.as_mut() {
            let pcm = vec![0u8; 16_000];
            asr_text = whisper
                .transcribe_pcm16_16k(&pcm, None)
                .unwrap_or_else(|e| format!("ERR: {e}"));
        }
        println!(
            "{}",
            serde_json::json!({
                "ok": true,
                "llama_loaded": state.llama.is_some(),
                "whisper_loaded": state.whisper.is_some(),
                "llama_model": state.llama_name,
                "whisper_model": state.whisper_name,
                "llm_reply": llm_reply,
                "asr_silence_probe": asr_text,
                "elapsed_ms": t0.elapsed().as_millis(),
            })
        );
        return;
    }

    let listener = TcpListener::bind(&args.listen)
        .unwrap_or_else(|e| panic!("bind {}: {e}", args.listen));
    eprintln!("[agy-sota-edge] v0.8.0 listening on http://{}", args.listen);
    let shared = Arc::new(Mutex::new(state));
    for stream in listener.incoming().flatten() {
        let st = Arc::clone(&shared);
        let max_tok = args.max_tokens;
        std::thread::spawn(move || handle_client(stream, st, max_tok));
    }
}
