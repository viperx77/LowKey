use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
use tiny_http::Request;

fn valid(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|c| c.is_ascii_hexdigit())
}
pub(crate) fn store(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}
fn list(dir: &Path) -> Result<Vec<Value>> {
    let mut entries = vec![];
    for f in fs::read_dir(dir)? {
        let p = f?.path();
        if p.extension().and_then(|s| s.to_str()) != Some("json")
            || !p.with_extension("track").is_file()
        {
            continue;
        }
        if let Ok(mut v) = serde_json::from_slice::<Value>(&fs::read(&p)?) {
            if v["id"].as_str().is_some_and(valid) {
                if let Some(art)=crate::artwork::metadata(&p.with_extension("album")){v["art"]=art}
                if let Ok(data)=fs::read(p.with_extension("pulse1")) {
                    if let Ok(pulse)=serde_json::from_slice::<Value>(&data) {
                        if pulse["bpm"].is_number(){
                            v["trackedBpm"]=pulse["bpm"].clone();
                            v["estimatedMeter"]=pulse["meter"].clone();
                        }
                    }
                }
                entries.push(v)
            }
        }
    }
    entries.sort_by_key(|v| std::cmp::Reverse(v["added"].as_u64()));
    Ok(entries)
}
pub fn route(req: &mut Request) -> Result<Vec<u8>> {
    if req.url().starts_with("/rs-") || req.url().starts_with("/rocksmith") {
        ensure!(crate::config::get().rocksmith.enabled,"Enable Rocksmith in Settings first.");
    }
    if matches!(req.url(),"/rs-art"|"/rs-preview") {
        let (p,_) = crate::rocksmith::selection(req)?;
        return if req.url()=="/rs-art"{crate::sng::companion::artwork(&p)}else{crate::sng::companion::preview(&p)}
    }
    if req.url() == "/rocksmith" {
        return crate::rocksmith::catalog();
    }
    if req.url() == "/rocksmith-main" {
        return crate::rocksmith::folder_catalog();
    }
    if req.url() == "/rs-chart" {
        let (p, _) = crate::rocksmith::selection(req)?;
        let (chart, _) = crate::sng::paths(&p)?;
        let arr = crate::sng::read(&chart)?;
        return Ok(serde_json::to_vec(&arr.notes)?);
    }
    let settings=crate::config::get();
    let dir=settings.paths.library.as_path();
    fs::create_dir_all(dir).with_context(||format!("Cannot open library at {}",dir.display()))?;
    if req.url()=="/art-auto" {
        let pref=dir.join("artwork.pref");
        let mut value=String::new();
        req.as_reader().take(8).read_to_string(&mut value)?;
        if matches!(value.as_str(),"true"|"false"){store(&pref,value.as_bytes())?;}
        return Ok(serde_json::to_vec(&(fs::read_to_string(pref).ok().and_then(|v|v.trim().parse::<bool>().ok()).unwrap_or(settings.imports.find_album_art)))?)
    }
    if req.url() == "/catalog" {
        return Ok(serde_json::to_vec(&list(dir)?)?);
    }
    let header = |key: &str| {
        req.headers()
            .iter()
            .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(key))
            .map(|h| h.value.to_string())
            .unwrap_or_default()
    };
    let id = header("x-track");
    ensure!(valid(&id), "Invalid song ID");
    let track = dir.join(format!("{id}.track"));
    let info = track.with_extension("json");
    let pdf = track.with_extension("pdfref");
    let album=track.with_extension("album");
    match req.url() {
        "/art-save" => {
            ensure!(track.is_file()&&info.is_file(),"Song no longer in library");
            crate::artwork::save(&album,req)
        }
        "/art-read" => {
            let raw=fs::read(album)?;
            let i=raw.iter().position(|&b|b==b'\n').context("Invalid album file")?;
            Ok(raw[i+1..].to_vec())
        }
        "/art-clear" => {
            if album.exists(){fs::remove_file(album)?}
            Ok(vec![])
        }
        "/cover" => Ok(fs::read(track.with_extension("dds")).unwrap_or_default()),
        "/companion" => Ok(fs::read(track.with_extension("chart1")).unwrap_or_else(|_|b"null".to_vec())),
        "/attach-chart" => {
            let (p,_)=crate::rocksmith::selection(req)?;
            let mut file=fs::File::open(&track)?;
            let mut size=[0u8;4];file.read_exact(&mut size)?;
            let score:Value=serde_json::from_reader(file.take(u32::from_le_bytes(size) as u64))?;
            let extra=crate::sng::companion::extra(&p)?;
            let original=score["notes"].as_array().context("No saved chart")?;
            let full=extra["parts"][2].as_array().context("No full chart")?;
            ensure!(score["chartBeats"].is_array() && original.len()==full.len() &&
              original.iter().zip(full).all(|(n,f)|n[3]==f[1]&&n[4]==f[2]&&
                (n[0].as_f64().unwrap_or(-1.)-f[0].as_f64().unwrap_or(-2.)).abs()<0.001),"This arrangement differs from the saved chart");
            let bytes=serde_json::to_vec(&extra)?;
            store(&track.with_extension("chart1"),&bytes)?;
            if let Ok(art)=crate::sng::companion::artwork(&p){
                let _=store(&track.with_extension("dds"),&art);
            }
            Ok(bytes)
        }
        "/pdf-save" => {
            ensure!(track.is_file(), "Open a saved song first.");
            let mut data = Vec::new();
            let limit=settings.imports.pdf_mb*1_000_000;
            req.as_reader().take((limit+1_000_001) as u64).read_to_end(&mut data)?;
            let split = data.iter().position(|&v| v==b'\n').context("Missing PDF metadata")?;
            ensure!(split < 1_000_000 && data.len()-split-1 <= limit && data[split+1..].starts_with(b"%PDF-"), "Invalid PDF or too large");
            let meta: Value = serde_json::from_slice(&data[..split])?;
            ensure!(meta["hits"].is_array() && meta["name"].is_string(), "Invalid reference");
            store(&pdf,&data)?;
            Ok(vec![])
        }
        "/pdf-info" => {
            if !pdf.exists() { return Ok(b"null".to_vec()) }
            use std::io::{BufRead,BufReader};
            let mut meta = Vec::new();
            BufReader::new(fs::File::open(pdf)?).take(1_000_000).read_until(b'\n', &mut meta)?;
            Ok(meta)
        }
        "/pdf-download" => {
            let data=fs::read(pdf)?;
            let split=data.iter().position(|&v| v==b'\n').context("Missing PDF metadata")?;
            Ok(data[split+1..].to_vec())
        }
        "/pdf-clear" => {
            if pdf.exists() {fs::remove_file(pdf)?;}
            Ok(vec![])
        }
        "/guide" => {
            let path = settings.paths.guides.join(format!("{id}.json"));
            Ok(fs::read(path).unwrap_or_else(|_| b"null".to_vec()))
        }
        "/open" => Ok(crate::techniques::open(&track,fs::read(&track).context("Saved song unavailable")?)),
        "/settings" => {
            let mut entry: Value = serde_json::from_slice(&fs::read(&info)?)?;
            let prefs: Value = serde_json::from_reader(req.as_reader().take(524288))?;
            ensure!(
                matches!(prefs["view"].as_str(), Some("tab" | "staff" | "both"))
                    && prefs["bpm"].is_number()
                    && prefs["phase"].is_number(),
                "Invalid score settings"
            );
            entry["settings"] = prefs;
            store(&info, &serde_json::to_vec(&entry)?)?;
            Ok(vec![])
        }
        "/remove" => {
            let _=fs::remove_file(track.with_extension("pulse1"));
            if album.exists(){fs::remove_file(album)?}
            let _=fs::remove_file(track.with_extension("dds"));
            let _=fs::remove_file(track.with_extension("chart1"));
            let _ = fs::remove_file(track.with_extension("tech1"));
            if pdf.exists() {fs::remove_file(pdf)?;}
            fs::remove_file(track)?;
            fs::remove_file(info)?;
            Ok(vec![])
        }
        url if url.starts_with("/split/") || url == "/rs-import" => {
            if info.is_file() && track.is_file() {
                std::io::copy(req.as_reader(), &mut std::io::sink())?;
                return Ok(fs::read(info)?);
            }
            let name = header("x-title");
            let gpu = header("x-engine") == "cuda";
            ensure!(name.len() <= 4096, "File name too long");
            let data = if req.url() == "/rs-import" {
                let (p, split) = crate::rocksmith::selection(req)?;
                crate::sng::import(&p, split, gpu)?
            } else {
                super::process(req, gpu)?
            };
            let len = u32::from_le_bytes(data[..4].try_into()?) as usize;
            let score: Value = serde_json::from_slice(&data[4..4 + len])?;
            let entry = json!({"id":id,"name":name,"added":SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis(),"duration":(data.len()-48-len) as f64/176400.0,"bpm":score["bpm"],"count":score["notes"].as_array().unwrap().len()});
            // Publish the catalog entry only after the entire audio and score file is durable.
            store(&track, &data)
                .context("Cannot save song. Check free space and Library folder permissions")?;
            let receipt = serde_json::to_vec(&entry)?;
            store(&info, &receipt)?;
            println!("Saved to Library. Ready to practice.");
            // The browser opens the audio separately, just like a catalog selection.
            Ok(receipt)
        }
        _ => anyhow::bail!("Unknown library action"),
    }
}
#[test]
fn catalog_requires_complete_pair() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let p = temp.path().join(format!("{}.json", "a".repeat(64)));
    store(&p, &serde_json::to_vec(&json!({"id":"a".repeat(64)}))?)?;
    assert!(list(temp.path())?.is_empty());
    store(&p.with_extension("track"), b"test")?;
    assert_eq!(list(temp.path())?.len(), 1);
    assert!(!valid("../outside"));
    Ok(())
}
