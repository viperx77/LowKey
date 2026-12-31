use super::*;
use std::process::Command;

fn root(p: &Path) -> Result<&Path> {
    p.ancestors().nth(3).context("Missing song root")
}
fn limited(p: &Path, limit: u64) -> Result<Vec<u8>> {
    let m = p.symlink_metadata()?;
    ensure!(m.is_file() && m.len() <= limit, "Invalid companion asset");
    Ok(fs::read(p)?)
}
fn vocals(path: &Path) -> Result<Vec<Value>> {
    let bytes = limited(path, 32_000_000)?;
    let mut r = Reader(&bytes);
    for n in [16, 44, 72, 2376] {
        r.skip(n)?;
    }
    let mut cues = vec![];
    for v in r.block(60)? {
        let t = float(v);
        let len = float(&v[8..]);
        let text = label(&v[12..]);
        if t.is_finite() && len.is_finite() && !text.is_empty() {
            cues.push(json!([t, len, text]))
        }
    }
    Ok(cues)
}
pub fn extra(p: &Path) -> Result<Value> {
    let (chart, _) = paths(p)?;
    let data = read(&chart)?;
    let doc: Value = serde_json::from_slice(&limited(p, 16_000_000)?)?;
    let a = &doc["Entries"]
        .as_object()
        .and_then(|o| o.values().next())
        .context("No manifest")?["Attributes"];
    let mut sections = vec![];
    for s in a["Sections"].as_array().into_iter().flatten() {
        if let (Some(name), Some(t), Some(end)) = (
            s["Name"].as_str(),
            s["StartTime"].as_f64(),
            s["EndTime"].as_f64(),
        ) {
            if end > t {
                sections.push(json!([t, end, name]))
            }
        }
    }
    let mut voice = vec![];
    let mut chords = vec![];
    if let Some(dir) = chart.parent() {
        let prefix = chart.file_stem().unwrap().to_string_lossy().to_lowercase();
        let prefix = prefix.trim_end_matches("_bass");
        let mut options = vec![];
        for file in fs::read_dir(dir)?.flatten() {
            let name = file.file_name().to_string_lossy().to_lowercase();
            if !name.ends_with(".sng") {
                continue;
            }
            if name == format!("{prefix}_vocals.sng") {
                voice = vocals(&file.path()).unwrap_or_default()
            }
            if name.starts_with(&format!("{prefix}_rhythm"))
                || name.starts_with(&format!("{prefix}_lead"))
            {
                options.push((
                    !name.starts_with(&format!("{prefix}_rhythm")),
                    name.len(),
                    file.path(),
                ))
            }
        }
        options.sort();
        for (_, _, path) in options {
            if let Ok(g) = limited(&path, 32_000_000).and_then(|b| parse_part(&b, true)) {
                if !g.harmony.is_empty() {
                    chords = g.harmony;
                    break;
                }
            }
        }
    }
    Ok(
        json!({"parts":data.parts,"sections":sections,"voice":voice,"chords":chords,"downbeats":data.downbeats}),
    )
}
pub fn artwork(p: &Path) -> Result<Vec<u8>> {
    let mut art = vec![];
    for file in fs::read_dir(root(p)?.join("gfxassets/album_art"))?.flatten() {
        let path = file.path();
        if path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("dds"))
        {
            let size = file.metadata()?.len();
            if size <= 1_200_000 {
                art.push((size, path))
            }
        }
    }
    art.sort();
    for (_, path) in art.into_iter().rev() {
        let bytes = limited(&path, 1_200_000)?;
        if bytes.len() >= 128 && bytes.starts_with(b"DDS ") && &bytes[84..88] == b"DXT1" {
            return Ok(bytes);
        }
    }
    Ok(vec![])
}
pub fn preview(p: &Path) -> Result<Vec<u8>> {
    let dir = root(p)?.join("audio/windows");
    let mut files = vec![];
    let mut wanted = None;
    for file in fs::read_dir(&dir)?.flatten() {
        let path = file.path();
        let name = file.file_name().to_string_lossy().to_lowercase();
        if name.ends_with("_preview.bnk") {
            let Ok(bank) = limited(&path, 4_000_000) else {
                continue;
            };
            let mut pos = 0;
            while pos + 8 <= bank.len() {
                let len = word(&bank[pos + 4..]);
                if pos + 8 + len > bank.len() {
                    break;
                }
                if &bank[pos..pos + 4] == b"DIDX" && len >= 12 {
                    wanted = Some(format!("{}.wem", word(&bank[pos + 8..])));
                    break;
                }
                pos += 8 + len;
            }
        }
        if name.ends_with(".wem") && file.file_type()?.is_file() {
            files.push((file.metadata()?.len(), name, path))
        }
    }
    files.sort();
    let item = files
        .iter()
        .find(|(_, name, _)| Some(name) == wanted.as_ref())
        .or_else(|| {
            if files.len() == 2 && files[0].0 * 2 < files[1].0 {
                files.first()
            } else {
                None
            }
        })
        .context("No preview available")?;
    ensure!(item.0 < 12_000_000, "Preview too large");
    let temp = tempfile::tempdir()?;
    let wav = temp.path().join("preview.wav");
    let result=Command::new(&crate::config::get().paths.decoder)
    .args(["-i", "-o"])
    .arg(&wav)
    .arg(&item.2)
    .output()?;
    ensure!(result.status.success(), "Could not decode preview");
    limited(&wav, 32_000_000)
}

#[test]
#[ignore]
fn companion_sample() -> Result<()> {
    let sample=crate::config::get().rocksmith.songs_folder.join("2minutes_p/manifests/songs_dlc_2minutes/2minutes_bass.json");
    let path=sample.as_path();
    let v = extra(path)?;
    assert_eq!(
        v["parts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p.as_array().unwrap().len())
            .collect::<Vec<_>>(),
        [496, 1286, 1859]
    );
    assert_eq!(v["sections"].as_array().unwrap().len(), 40);
    assert_eq!(v["voice"].as_array().unwrap().len(), 393);
    let full = v["parts"][2].as_array().unwrap();
    assert_eq!(
        full.iter()
            .filter(|n| n[7].as_array().unwrap().len() == 1)
            .count(),
        2
    );
    for field in [5, 6] {
        assert_eq!(
            full.iter()
                .filter(|n| n[field].as_i64().unwrap() >= 0)
                .count(),
            3
        );
    }
    assert!(!v["chords"].as_array().unwrap().is_empty());
    assert_eq!(artwork(path)?.len(), 32896);
    Ok(())
}
