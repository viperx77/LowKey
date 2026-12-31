//! Online lookups only receive a text query or a Deezer artwork identifier.
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Read},
    path::Path,
    process::Command,
    sync::Mutex,
};
use tiny_http::{Header, Request, Response};

fn escape(q: &str) -> String {
    let mut s = String::new();
    for b in q.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            s.push(b as char)
        } else {
            s.push_str(&format!("%{b:02X}"))
        }
    }
    s
}

fn download(url: &str) -> Result<Vec<u8>> {
    let curl = std::env::var_os("SystemRoot").context("Missing Windows system directory")?;
    let mut cmd = Command::new(Path::new(&curl).join("System32/curl.exe"));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let out = cmd
        .args([
            "-q",
            "--silent",
            "--fail",
            "--proto",
            "=https",
            "--connect-timeout",
            "4",
            "--max-time",
            "12",
            "--max-filesize",
            "2000000",
            "--url",
            url,
        ])
        .output()
        .context("Windows curl is unavailable")?;
    ensure!(
        out.status.success() && out.stdout.len() <= 2_000_000,
        "Artwork service unavailable. Check your connection or try again later."
    );
    Ok(out.stdout)
}
fn valid_key(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit())
}
fn lookup(req: &mut Request) -> Result<Vec<u8>> {
    let mut q = String::new();
    req.as_reader().take(1025).read_to_string(&mut q)?;
    let q = q.trim();
    ensure!(!q.is_empty() && q.len() <= 1024, "Enter a song title");
    if req.url() == "/art-image" {
        ensure!(valid_key(q), "Invalid album ID");
        let raw = download(&format!(
            "https://cdn-images.dzcdn.net/images/cover/{q}/500x500-000000-80-0-0.jpg"
        ))?;
        ensure!(
            raw.starts_with(&[255, 216, 255]),
            "No JPEG artwork available"
        );
        return Ok(raw);
    }
    static LOCK: Mutex<()> = Mutex::new(());
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let raw = download(&format!(
        "https://api.deezer.com/search?q={}&limit=12",
        escape(q)
    ))?;
    let doc: Value = serde_json::from_slice(&raw)?;
    let rows = doc["data"]
        .as_array()
        .context("No catalog response. Try again later.")?;
    let mut out = vec![];
    for r in rows {
        let a = &r["album"];
        if !a["md5_image"].as_str().is_some_and(valid_key) {
            continue;
        }
        if !r["artist"]["name"].is_string() || !r["title"].is_string() || !a["title"].is_string() {
            continue;
        }
        out.push(json!({"artist":r["artist"]["name"],"title":r["title"],"album":a["title"],"key":a["md5_image"],"seconds":r["duration"],"rank":r["rank"]}));
    }
    Ok(serde_json::to_vec(&out)?)
}
pub fn serve(mut req: Request) {
    let (status, body) = match lookup(&mut req) {
        Ok(v) => (200, v),
        Err(e) => (400, e.to_string().into_bytes()),
    };
    let _ = req.respond(
        Response::from_data(body)
            .with_status_code(status)
            .with_header(Header::from_bytes("Content-Type", "application/octet-stream").unwrap())
            .with_header(Header::from_bytes("Cache-Control", "no-store").unwrap()),
    );
}

// Store text and JPEG together so a failed replacement preserves the old cover.
pub fn metadata(path: &Path) -> Option<Value> {
    let mut buf = vec![];
    BufReader::new(fs::File::open(path).ok()?)
        .take(8192)
        .read_until(b'\n', &mut buf)
        .ok()?;
    serde_json::from_slice(&buf).ok()
}
pub fn save(path: &Path, req: &mut Request) -> Result<Vec<u8>> {
    let mut raw = vec![];
    req.as_reader().take(2_010_000).read_to_end(&mut raw)?;
    let i = raw
        .iter()
        .position(|&b| b == b'\n')
        .context("Missing artwork details")?;
    ensure!(
        i < 8192 && raw.len() <= 2_008_192 && raw[i + 1..].starts_with(&[255, 216, 255]),
        "Invalid artwork"
    );
    let fields: Value = serde_json::from_slice(&raw[..i])?;
    for key in ["artist", "title", "album", "key"] {
        ensure!(
            fields[key]
                .as_str()
                .is_some_and(|s| !s.is_empty() && s.len() <= 1024),
            "Missing album field"
        );
    }
    ensure!(
        valid_key(fields["key"].as_str().unwrap()),
        "Invalid cover ID"
    );
    crate::library::store(path, &raw)?;
    Ok(vec![])
}
#[test]
fn url_parameters() {
    assert_eq!(escape("A&B #1"), "A%26B%20%231");
    assert!(!valid_key("../cover.jpg"));
}
