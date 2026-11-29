#![deny(clippy::float_arithmetic)]

//! Zero-float wire codecs for pure-Rust `ultrawire` (`:9120`):
//! - Embedded FASM `ultrawire_wire_simd.wasm` (`v128` unmask + ZENO FNV + PCM16 mean abs)
//! - RFC 3174 SHA-1, Base64, and RFC 6455 WebSocket frames using ARM64 `ws_xor_mask_asm`
//! - HTTP/1.0 + HTTP/1.1 request parser, response serializer, and raw-TCP HTTP/1.1 client
//! - Escape-safe JSON parser/emitter and Howard Hinnant civil UTC RFC 3339 formatter

use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::asm_aarch64::ws_xor_mask_asm;

/// Embedded FASM-assembled `ultrawire` `v128` SIMD WebSocket/B3/PCM16 kernel (`wasm/ultrawire_wire_simd.wasm`).
pub const UW_WIRE_SIMD_WASM: &[u8] = include_bytes!("../wasm/ultrawire_wire_simd.wasm");

const WS_GUID: &[u8] = b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
const MAX_HTTP_BODY_BYTES: usize = 1024 * 1024;
const MAX_CLIENT_BODY_BYTES: usize = 4 * 1024 * 1024;
const MAX_WS_FRAME_BYTES: usize = 1024 * 1024;

/// Formats the current wall-clock UTC timestamp in RFC 3339 nanosecond form using integer civil math.
#[must_use]
pub fn now_rfc3339_utc() -> String {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format_unix_secs_nanos_rfc3339(dur.as_secs(), dur.subsec_nanos())
}

/// Formats seconds + nanoseconds since Unix epoch as `YYYY-MM-DDTHH:MM:SS.nnnnnnnnnZ`.
#[must_use]
pub fn format_unix_secs_nanos_rfc3339(secs: u64, nanos: u32) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hh = rem / 3_600;
    let mm = (rem % 3_600) / 60;
    let ss = rem % 60;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{hh:02}:{mm:02}:{ss:02}.{nanos:09}Z"
    )
}

const fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    (year, m as u32, d as u32)
}

/// Standard RFC 3174 SHA-1 digest used exclusively for RFC 6455 `Sec-WebSocket-Accept`.
#[must_use]
pub fn sha1_digest(data: &[u8]) -> [u8; 20] {
    let mut h0: u32 = 0x6745_2301;
    let mut h1: u32 = 0xEFCD_AB89;
    let mut h2: u32 = 0x98BA_DCFE;
    let mut h3: u32 = 0x1032_5476;
    let mut h4: u32 = 0xC3D2_E1F0;

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity((data.len() + 9).div_ceil(64) * 64);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    let mut w = [0u32; 80];
    for chunk in padded.as_chunks::<64>().0 {
        for (i, word_bytes) in chunk.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*word_bytes);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h0, h1, h2, h3, h4);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A82_7999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDCu32),
                _ => (b ^ c ^ d, 0xCA62_C1D6u32),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }

    let mut out = [0u8; 20];
    out[0..4].copy_from_slice(&h0.to_be_bytes());
    out[4..8].copy_from_slice(&h1.to_be_bytes());
    out[8..12].copy_from_slice(&h2.to_be_bytes());
    out[12..16].copy_from_slice(&h3.to_be_bytes());
    out[16..20].copy_from_slice(&h4.to_be_bytes());
    out
}

/// Standard Base64 encoder without external crates.
#[must_use]
pub fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    let mut i = 0usize;
    while i + 3 <= data.len() {
        let n = (u32::from(data[i]) << 16) | (u32::from(data[i + 1]) << 8) | u32::from(data[i + 2]);
        out.push(char::from(TABLE[((n >> 18) & 0x3F) as usize]));
        out.push(char::from(TABLE[((n >> 12) & 0x3F) as usize]));
        out.push(char::from(TABLE[((n >> 6) & 0x3F) as usize]));
        out.push(char::from(TABLE[(n & 0x3F) as usize]));
        i += 3;
    }
    let rem = data.len() - i;
    if rem == 1 {
        let n = u32::from(data[i]) << 16;
        out.push(char::from(TABLE[((n >> 18) & 0x3F) as usize]));
        out.push(char::from(TABLE[((n >> 12) & 0x3F) as usize]));
        out.push('=');
        out.push('=');
    } else if rem == 2 {
        let n = (u32::from(data[i]) << 16) | (u32::from(data[i + 1]) << 8);
        out.push(char::from(TABLE[((n >> 18) & 0x3F) as usize]));
        out.push(char::from(TABLE[((n >> 12) & 0x3F) as usize]));
        out.push(char::from(TABLE[((n >> 6) & 0x3F) as usize]));
        out.push('=');
    }
    out
}

/// Computes RFC 6455 `Sec-WebSocket-Accept` from a trimmed `Sec-WebSocket-Key`.
#[must_use]
pub fn compute_ws_accept(key: &str) -> String {
    let trimmed = key.trim().as_bytes();
    let mut combined = Vec::with_capacity(trimmed.len() + WS_GUID.len());
    combined.extend_from_slice(trimmed);
    combined.extend_from_slice(WS_GUID);
    base64_encode(&sha1_digest(&combined))
}

/// Writes an unmasked RFC 6455 server WebSocket frame with a stack `[u8; 522]` zero-heap fast path.
pub fn write_ws_frame<W: Write>(w: &mut W, opcode: u8, payload: &[u8]) -> io::Result<()> {
    let mut hdr = [0u8; 10];
    hdr[0] = 0x80 | (opcode & 0x0F);
    let n = payload.len();
    let hdr_len = if n <= 125 {
        hdr[1] = n as u8;
        2
    } else if n <= 65_535 {
        hdr[1] = 126;
        hdr[2..4].copy_from_slice(&(n as u16).to_be_bytes());
        4
    } else {
        hdr[1] = 127;
        hdr[2..10].copy_from_slice(&(n as u64).to_be_bytes());
        10
    };

    if hdr_len + n <= 522 {
        let mut stack_buf = [0u8; 522];
        stack_buf[..hdr_len].copy_from_slice(&hdr[..hdr_len]);
        stack_buf[hdr_len..hdr_len + n].copy_from_slice(payload);
        w.write_all(&stack_buf[..hdr_len + n])?;
        return w.flush();
    }

    let mut heap_buf = Vec::with_capacity(hdr_len + n);
    heap_buf.extend_from_slice(&hdr[..hdr_len]);
    heap_buf.extend_from_slice(payload);
    w.write_all(&heap_buf)?;
    w.flush()
}

/// Reads an RFC 6455 WebSocket frame and unmasks client-masked payloads via ARM64 `ws_xor_mask_asm`.
pub fn read_ws_frame<R: Read>(r: &mut R) -> io::Result<(u8, Vec<u8>)> {
    let mut hdr = [0u8; 2];
    r.read_exact(&mut hdr)?;
    let opcode = hdr[0] & 0x0F;
    let masked = (hdr[1] & 0x80) != 0;
    let mut len = u64::from(hdr[1] & 0x7F);
    if len == 126 {
        let mut ext = [0u8; 2];
        r.read_exact(&mut ext)?;
        len = u64::from(u16::from_be_bytes(ext));
    } else if len == 127 {
        let mut ext = [0u8; 8];
        r.read_exact(&mut ext)?;
        len = u64::from_be_bytes(ext);
    }
    if len > MAX_WS_FRAME_BYTES as u64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "ws frame exceeds 1 MiB limit",
        ));
    }
    let mut mask_key = [0u8; 4];
    if masked {
        r.read_exact(&mut mask_key)?;
    }
    let mut payload = vec![0u8; len as usize];
    if !payload.is_empty() {
        r.read_exact(&mut payload)?;
        if masked {
            ws_xor_mask_asm(&mut payload, mask_key);
        }
    }
    Ok((opcode, payload))
}

#[derive(Clone, Debug)]
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub raw_query: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl HttpRequest {
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    #[must_use]
    pub fn query_param(&self, name: &str) -> Option<String> {
        parse_query_param(&self.raw_query, name)
    }
}

/// Parses URL-encoded query parameters (`?a=1&b=hello+world%21`).
#[must_use]
pub fn parse_query_param(raw_query: &str, name: &str) -> Option<String> {
    for pair in raw_query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        if url_decode(k) == name {
            return Some(url_decode(v));
        }
    }
    None
}

#[must_use]
pub fn url_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
        } else if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
            out.push(bytes[i]);
            i += 1;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Percent-encodes a query component for outbound HTTP requests.
#[must_use]
pub fn url_encode(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len() + 8);
    for &b in input.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(b));
        } else if b == b' ' {
            out.push('+');
        } else {
            out.push('%');
            out.push(char::from(HEX[usize::from(b >> 4)]));
            out.push(char::from(HEX[usize::from(b & 0x0F)]));
        }
    }
    out
}

const fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Reads one HTTP/1.0 or HTTP/1.1 request and returns the parsed request plus the underlying `BufReader`
/// (preserving buffered bytes for WebSocket upgrade handoffs).
pub fn read_http_request(stream: TcpStream) -> io::Result<(HttpRequest, BufReader<TcpStream>)> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    let n = reader.read_line(&mut line)?;
    if n == 0 {
        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "empty request"));
    }
    let req_line = line.trim_end_matches(['\r', '\n']);
    let mut parts = req_line.split_whitespace();
    let method = parts
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing method"))?
        .to_ascii_uppercase();
    let target = parts
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing target"))?;
    let (raw_path, raw_query) = target.split_once('?').unwrap_or((target, ""));
    let path = if raw_path.starts_with('/') {
        raw_path.to_string()
    } else if let Some(after_scheme) = raw_path.strip_prefix("http://").or_else(|| raw_path.strip_prefix("https://")) {
        match after_scheme.find('/') {
            Some(idx) => after_scheme[idx..].to_string(),
            None => "/".to_string(),
        }
    } else {
        format!("/{raw_path}")
    };
    let raw_query = raw_query.to_string();

    let mut headers = Vec::with_capacity(16);
    for _ in 0..128 {
        line.clear();
        let read_n = reader.read_line(&mut line)?;
        if read_n == 0 {
            break;
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            headers.push((k.trim().to_string(), v.trim().to_string()));
        }
    }

    let is_chunked = headers
        .iter()
        .any(|(k, v)| k.eq_ignore_ascii_case("Transfer-Encoding") && v.to_ascii_lowercase().contains("chunked"));
    let content_len = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("Content-Length"))
        .and_then(|(_, v)| v.trim().parse::<usize>().ok())
        .unwrap_or(0);

    let body = if is_chunked {
        read_chunked_body(&mut reader, MAX_HTTP_BODY_BYTES)?
    } else if content_len > 0 {
        let cap = content_len.min(MAX_HTTP_BODY_BYTES);
        let mut buf = vec![0u8; cap];
        reader.read_exact(&mut buf)?;
        buf
    } else {
        Vec::new()
    };

    Ok((
        HttpRequest {
            method,
            path,
            raw_query,
            headers,
            body,
        },
        reader,
    ))
}

fn read_chunked_body<R: BufRead>(reader: &mut R, limit: usize) -> io::Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let size_hex = line.trim().split(';').next().unwrap_or("0").trim();
        let chunk_len = usize::from_str_radix(size_hex, 16)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "bad chunk size"))?;
        if chunk_len == 0 {
            loop {
                line.clear();
                if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
                    break;
                }
            }
            break;
        }
        if out.len().saturating_add(chunk_len) > limit {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "chunked body exceeds limit",
            ));
        }
        let start = out.len();
        out.resize(start + chunk_len, 0);
        reader.read_exact(&mut out[start..])?;
        let mut crlf = [0u8; 2];
        reader.read_exact(&mut crlf)?;
    }
    Ok(out)
}

#[must_use]
pub const fn http_reason_phrase(status: u16) -> &'static str {
    match status {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        422 => "Unprocessable Entity",
        426 => "Upgrade Required",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        _ => "OK",
    }
}

/// Writes an HTTP/1.1 response with explicit `Content-Length`, skipping body write on `HEAD`.
pub fn write_http_response<W: Write>(
    w: &mut W,
    status: u16,
    headers: &[(&str, &str)],
    body: &[u8],
    is_head: bool,
) -> io::Result<()> {
    let reason = http_reason_phrase(status);
    let mut head = format!("HTTP/1.1 {status} {reason}\r\n");
    let mut has_len = false;
    let mut has_conn = false;
    for (k, v) in headers {
        if k.eq_ignore_ascii_case("Content-Length") {
            has_len = true;
        }
        if k.eq_ignore_ascii_case("Connection") {
            has_conn = true;
        }
        head.push_str(k);
        head.push_str(": ");
        head.push_str(v);
        head.push_str("\r\n");
    }
    if !has_len {
        head.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    if !has_conn {
        head.push_str("Connection: close\r\n");
    }
    head.push_str("\r\n");
    w.write_all(head.as_bytes())?;
    if !is_head && !body.is_empty() {
        w.write_all(body)?;
    }
    w.flush()
}

/// Parses `http://host:port/path` into `(host_port, request_target, host_header)`.
fn parse_http_url(url: &str) -> Result<(String, String, String), String> {
    let rest = url
        .trim()
        .strip_prefix("http://")
        .ok_or_else(|| format!("only plain http:// URLs supported: {url}"))?;
    let (host_port_raw, path_raw) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    let connect_addr = if host_port_raw.contains(':') {
        host_port_raw.to_string()
    } else {
        format!("{host_port_raw}:80")
    };
    Ok((connect_addr, path_raw.to_string(), host_port_raw.to_string()))
}

/// Pure `std::net::TcpStream` HTTP/1.1 client supporting `Content-Length`, `chunked`, and EOF framing.
pub fn http_call_tcp(
    method: &str,
    url: &str,
    extra_headers: &[(&str, &str)],
    body: Option<&[u8]>,
    timeout: Duration,
) -> Result<(u16, Vec<u8>), String> {
    let (addr_str, path, host_hdr) = parse_http_url(url)?;
    let addrs: Vec<_> = addr_str
        .to_socket_addrs()
        .map_err(|e| format!("resolve {addr_str}: {e}"))?
        .collect();
    let addr = addrs
        .into_iter()
        .next()
        .ok_or_else(|| format!("no address resolved for {addr_str}"))?;
    let mut stream =
        TcpStream::connect_timeout(&addr, timeout).map_err(|e| format!("connect {addr_str}: {e}"))?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));

    let payload = body.unwrap_or(&[]);
    let mut req = format!("{method} {path} HTTP/1.1\r\nHost: {host_hdr}\r\nConnection: close\r\n");
    let mut has_len = false;
    for (k, v) in extra_headers {
        if k.eq_ignore_ascii_case("Content-Length") {
            has_len = true;
        }
        req.push_str(k);
        req.push_str(": ");
        req.push_str(v);
        req.push_str("\r\n");
    }
    if !has_len && (!payload.is_empty() || method == "POST" || method == "PUT") {
        req.push_str(&format!("Content-Length: {}\r\n", payload.len()));
    }
    req.push_str("\r\n");
    stream
        .write_all(req.as_bytes())
        .and_then(|_| {
            if !payload.is_empty() {
                stream.write_all(payload)?;
            }
            stream.flush()
        })
        .map_err(|e| format!("write {url}: {e}"))?;

    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    if reader
        .read_line(&mut line)
        .map_err(|e| format!("read status {url}: {e}"))?
        == 0
    {
        return Err(format!("empty HTTP response from {url}"));
    }
    let status: u16 = line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .ok_or_else(|| format!("bad HTTP status line from {url}: {}", line.trim()))?;

    let mut content_len: Option<usize> = None;
    let mut chunked = false;
    loop {
        line.clear();
        let n = reader
            .read_line(&mut line)
            .map_err(|e| format!("read hdr {url}: {e}"))?;
        if n == 0 || line.trim_end_matches(['\r', '\n']).is_empty() {
            break;
        }
        if let Some((k, v)) = line.trim_end_matches(['\r', '\n']).split_once(':') {
            if k.eq_ignore_ascii_case("Transfer-Encoding")
                && v.to_ascii_lowercase().contains("chunked")
            {
                chunked = true;
            } else if k.eq_ignore_ascii_case("Content-Length") {
                content_len = v.trim().parse::<usize>().ok();
            }
        }
    }

    let resp_body = if chunked {
        read_chunked_body(&mut reader, MAX_CLIENT_BODY_BYTES).map_err(|e| e.to_string())?
    } else if let Some(len) = content_len {
        let cap = len.min(MAX_CLIENT_BODY_BYTES);
        let mut buf = vec![0u8; cap];
        reader
            .read_exact(&mut buf)
            .map_err(|e| format!("read body {url}: {e}"))?;
        buf
    } else {
        let mut buf = Vec::new();
        let mut limited = reader.take(MAX_CLIENT_BODY_BYTES as u64);
        limited
            .read_to_end(&mut buf)
            .map_err(|e| format!("read EOF body {url}: {e}"))?;
        buf
    };

    Ok((status, resp_body))
}

/// Escapes a string safely for JSON emission without external crates.
#[must_use]
pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

fn find_json_value_start<'a>(raw: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let mut search_from = 0usize;
    while let Some(pos) = raw[search_from..].find(&needle) {
        let after_key = &raw[search_from + pos + needle.len()..];
        let trimmed = after_key.trim_start();
        if let Some(after_colon) = trimmed.strip_prefix(':') {
            return Some(after_colon.trim_start());
        }
        search_from += pos + needle.len();
    }
    None
}

fn parse_json_string_at(s: &str) -> Option<(String, &str)> {
    let mut chars = s.char_indices();
    let (_, first) = chars.next()?;
    if first != '"' {
        return None;
    }
    let mut out = String::new();
    let mut escaped = false;
    while let Some((idx, ch)) = chars.next() {
        if escaped {
            match ch {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'u' => {
                    let rest = &s[idx + 1..];
                    if rest.len() >= 4 {
                        if let Ok(code) = u32::from_str_radix(&rest[..4], 16) {
                            if let Some(uc) = char::from_u32(code) {
                                out.push(uc);
                            }
                            for _ in 0..4 {
                                chars.next();
                            }
                        }
                    }
                }
                other => out.push(other),
            }
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return Some((out, &s[idx + 1..]));
        } else {
            out.push(ch);
        }
    }
    None
}

#[must_use]
pub fn extract_json_str(raw: &str, key: &str) -> Option<String> {
    let val = find_json_value_start(raw, key)?;
    parse_json_string_at(val).map(|(s, _)| s)
}

#[must_use]
pub fn extract_json_i64(raw: &str, key: &str) -> Option<i64> {
    let val = find_json_value_start(raw, key)?;
    let end = val
        .find(|c: char| !c.is_ascii_digit() && c != '-')
        .unwrap_or(val.len());
    val[..end].parse::<i64>().ok()
}

#[must_use]
pub fn extract_json_u64(raw: &str, key: &str) -> Option<u64> {
    let val = find_json_value_start(raw, key)?;
    let end = val
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(val.len());
    val[..end].parse::<u64>().ok()
}

#[must_use]
pub fn extract_json_bool(raw: &str, key: &str) -> Option<bool> {
    let val = find_json_value_start(raw, key)?;
    if val.starts_with("true") {
        Some(true)
    } else if val.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

#[must_use]
pub fn extract_json_raw_value(raw: &str, key: &str) -> Option<String> {
    let val = find_json_value_start(raw, key)?;
    if let Some(first) = val.chars().next() {
        if first == '"' {
            let mut esc = false;
            for (idx, ch) in val.char_indices().skip(1) {
                if esc {
                    esc = false;
                } else if ch == '\\' {
                    esc = true;
                } else if ch == '"' {
                    return Some(val[..=idx].to_string());
                }
            }
            return None;
        } else if first == '{' || first == '[' {
            let close = if first == '{' { '}' } else { ']' };
            let mut depth = 0i32;
            let mut in_str = false;
            let mut esc = false;
            for (idx, ch) in val.char_indices() {
                if in_str {
                    if esc {
                        esc = false;
                    } else if ch == '\\' {
                        esc = true;
                    } else if ch == '"' {
                        in_str = false;
                    }
                } else if ch == '"' {
                    in_str = true;
                } else if ch == first {
                    depth += 1;
                } else if ch == close {
                    depth -= 1;
                    if depth == 0 {
                        return Some(val[..=idx].to_string());
                    }
                }
            }
            return None;
        }
    }
    let end = val.find([',', '}', ']', '\n', '\r', ' ']).unwrap_or(val.len());
    let tok = val[..end].trim();
    if tok.is_empty() {
        None
    } else {
        Some(tok.to_string())
    }
}

#[must_use]
pub fn extract_json_str_array(raw: &str, key: &str) -> Vec<String> {
    let Some(arr_str) = extract_json_raw_value(raw, key) else {
        return Vec::new();
    };
    let Some(mut rest) = arr_str.strip_prefix('[') else {
        return Vec::new();
    };
    let mut out = Vec::new();
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == ',');
        if rest.is_empty() || rest.starts_with(']') {
            break;
        }
        if let Some((s, rem)) = parse_json_string_at(rest) {
            out.push(s);
            rest = rem;
        } else {
            break;
        }
    }
    out
}

/// Extracts a flat JSON string->string object map (such as `style_changes` from `cheet-api`).
#[must_use]
pub fn extract_json_string_map(raw: &str, key: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let Some(obj_str) = extract_json_raw_value(raw, key) else {
        return map;
    };
    let Some(mut rest) = obj_str.strip_prefix('{') else {
        return map;
    };
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == ',');
        if rest.is_empty() || rest.starts_with('}') {
            break;
        }
        let Some((k, after_k)) = parse_json_string_at(rest) else {
            break;
        };
        let after_colon = after_k.trim_start();
        let Some(val_start) = after_colon.strip_prefix(':') else {
            break;
        };
        let val_start = val_start.trim_start();
        if let Some((v, rem)) = parse_json_string_at(val_start) {
            map.insert(k, v);
            rest = rem;
        } else {
            break;
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::osc9000_simd_css::audit_wasm_zero_float_opcodes;

    #[test]
    fn ws_accept_matches_rfc6455_golden_vector() {
        assert_eq!(
            compute_ws_accept("dGhlIHNhbXBsZSBub25jZQ=="),
            "s3pPLMBiTxaQ9kYGzzhZRbK+xOo="
        );
    }

    #[test]
    fn wire_simd_wasm_has_valid_header_and_zero_float_opcodes() {
        let audit = audit_wasm_zero_float_opcodes(UW_WIRE_SIMD_WASM);
        assert!(audit.valid_magic_version);
        assert_eq!(audit.byte_len, 396);
        assert_eq!(audit.float_opcode_count, 0);
        assert!(UW_WIRE_SIMD_WASM
            .windows(b"uw_ws_unmask_v128".len())
            .any(|w| w == b"uw_ws_unmask_v128"));
    }

    #[test]
    fn ws_frame_write_and_read_roundtrips_with_arm64_unmask() {
        let payload = b"ultrawire rust+arm64-asm {<3,<3,<3}+1";
        let key = [0x37u8, 0xFA, 0x21, 0x3D];
        let mut masked_payload = payload.to_vec();
        ws_xor_mask_asm(&mut masked_payload, key);

        let mut wire = Vec::new();
        wire.push(0x81);
        wire.push(0x80 | (payload.len() as u8));
        wire.extend_from_slice(&key);
        wire.extend_from_slice(&masked_payload);

        let (op, unmasked) = read_ws_frame(&mut &wire[..]).unwrap();
        assert_eq!(op, 0x01);
        assert_eq!(unmasked, payload);

        let mut out = Vec::new();
        write_ws_frame(&mut out, 0x01, payload).unwrap();
        let (op2, decoded2) = read_ws_frame(&mut &out[..]).unwrap();
        assert_eq!(op2, 0x01);
        assert_eq!(decoded2, payload);
    }

    #[test]
    fn json_extractors_handle_arrays_maps_and_escapes() {
        let sample = r##"{
            "message":"line1\n\"quoted\"",
            "polarity":-1,
            "reset":true,
            "boost_terms":["Matyas","Corviniana"],
            "style_changes":{"--primary-color":"#ff71ce","--bad":"url(evil)"}
        }"##;
        assert_eq!(
            extract_json_str(sample, "message").as_deref(),
            Some("line1\n\"quoted\"")
        );
        assert_eq!(extract_json_i64(sample, "polarity"), Some(-1));
        assert_eq!(extract_json_bool(sample, "reset"), Some(true));
        assert_eq!(
            extract_json_str_array(sample, "boost_terms"),
            vec!["Matyas", "Corviniana"]
        );
        let styles = extract_json_string_map(sample, "style_changes");
        assert_eq!(styles.get("--primary-color").map(String::as_str), Some("#ff71ce"));
    }

    #[test]
    fn unix_epoch_and_known_date_format_correctly() {
        assert_eq!(
            format_unix_secs_nanos_rfc3339(0, 0),
            "1970-01-01T00:00:00.000000000Z"
        );
        assert_eq!(
            format_unix_secs_nanos_rfc3339(1_764_316_800, 123_456_789),
            "2025-11-28T08:00:00.123456789Z"
        );
    }
}
