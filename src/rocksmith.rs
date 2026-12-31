use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
static FILES: LazyLock<Mutex<BTreeMap<String, PathBuf>>> = LazyLock::new(Default::default);
pub fn selection(req: &mut tiny_http::Request) -> Result<(PathBuf, bool)> {
    let data: Value = serde_json::from_reader(req.as_reader().take(4096))?;
    let key = data["key"].as_str().unwrap_or("");
    let files = FILES.lock().unwrap();
    let path = files
        .get(key)
        .ok_or_else(|| anyhow::anyhow!("Rescan Rocksmith folders and try again."))?;
    Ok((path.clone(), data["split"].as_bool() == Some(true)))
}
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::Read,
    path::Path,
};

const MAIN_PREFIX: &str = "folder/";

fn read_member(z: &mut zip::ZipArchive<File>, name: &str, limit: u64) -> Result<String> {
    let mut f = z.by_name(name)?;
    ensure!(f.size() <= limit, "Reference exceeds size limit");
    let mut text = String::new();
    (&mut f).take(limit + 1).read_to_string(&mut text)?;
    ensure!(text.len() as u64 <= limit, "Reference exceeds size limit");
    Ok(text)
}
fn read_bass(path: &Path) -> Result<Value> {
    let mut z = zip::ZipArchive::new(File::open(path)?)?;
    let manifest = read_member(&mut z, "manifest.yaml", 65536)?;
    let field = |key: &str| {
        manifest
            .lines()
            .find_map(|s| s.strip_prefix(key))
            .unwrap_or("")
            .trim()
            .trim_matches('"')
    };
    let a: Value =
        serde_json::from_str(&read_member(&mut z, "arrangements/bass.json", 16_777_216)?)?;
    ensure!(
        a["capo"].as_i64().unwrap_or(0) == 0
            && a["tuning"]
                .as_array()
                .is_some_and(|v| v.len() >= 4 && v[..4].iter().all(|x| x.as_i64() == Some(0))),
        "Standard tuning required"
    );
    let mut notes = vec![];
    for n in a["notes"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("No bass notes"))?
    {
        if let (Some(t), Some(s), Some(f)) = (n["t"].as_f64(), n["s"].as_u64(), n["f"].as_u64()) {
            if s < 4 && f <= 24 && t >= 0. {
                notes.push((t, 3 - s, f))
            }
        }
    }
    notes.sort_by(|a, b| a.0.total_cmp(&b.0));
    ensure!(
        (3..=12000).contains(&notes.len()),
        "Unsupported arrangement length"
    );
    Ok(json!({"title":field("title:"),"artist":field("artist:"),"notes":notes}))
}

fn key(name: &str) -> String {
    let s = name.to_lowercase();
    s.strip_suffix("_p")
        .or_else(|| s.strip_suffix("_m"))
        .unwrap_or(&s)
        .to_owned()
}
#[derive(Default)]
struct Index {
    files: BTreeMap<String, PathBuf>,
    items: BTreeMap<String, Value>,
    count: usize,
    skipped: usize,
}
impl Index {
    fn scan(&mut self, root: &Path, depth: usize) {
        if depth > crate::config::get().rocksmith.scan_depth {
            return;
        }
        let Ok(entries) = fs::read_dir(root) else {
            return;
        };
        for e in entries.flatten() {
            let Ok(kind) = e.file_type() else { continue };
            let path = e.path();
            if kind.is_dir() {
                self.scan(&path, depth + 1);
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            let ext = path
                .extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase();
            if ext == "json"
                && e.file_name()
                    .to_string_lossy()
                    .to_lowercase()
                    .ends_with("_bass.json")
            {
                let Ok(info) = crate::sng::manifest(&path) else {
                    continue;
                };
                let Ok((chart, wem)) = crate::sng::paths(&path) else {
                    continue;
                };
                let stem = path.file_stem().unwrap().to_string_lossy().to_lowercase();
                let mut id = key(stem.trim_end_matches("_bass"));
                if self.files.contains_key(&id) {
                    id = stem.clone()
                }
                let row = self
                    .items
                    .entry(id.clone())
                    .or_insert_with(|| json!({"paths":[]}));
                row["paths"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!(chart.to_string_lossy()));
                row["chart"] = info;
                row["chart"]["path"] = json!(chart.to_string_lossy());
                row["chart"]["audio"] = json!(wem.is_some());
                self.files.insert(id, path);
                continue;
            }
            if ext != "psarc" && ext != "sloppak" {
                continue;
            }
            let k = key(&path.file_stem().unwrap_or_default().to_string_lossy());
            let row = self.items.entry(k).or_insert_with(|| json!({"paths":[]}));
            row["paths"]
                .as_array_mut()
                .unwrap()
                .push(json!(path.to_string_lossy()));
            if ext == "psarc" {
                self.count += 1;
                continue;
            }
            match read_bass(&path) {
                Ok(mut bass) => {
                    bass["path"] = json!(path.to_string_lossy());
                    row["bass"] = bass
                }
                Err(_) => self.skipped += 1,
            }
        }
    }
}
pub fn catalog() -> Result<Vec<u8>> {
    let mut index = Index::default();
    let settings=&crate::config::get().rocksmith;
    let mut roots:Vec<_>=settings.reference_folders.iter().filter(|r|r.is_dir()).collect();
    if settings.songs_folder.is_dir()&&!roots.iter().any(|r|settings.songs_folder.starts_with(r)){
        roots.push(&settings.songs_folder);
    }
    for root in &roots {
        index.scan(Path::new(root), 0)
    }
    register(index.files, false);
    Ok(serde_json::to_vec(
        &json!({"items":index.items,"roots":roots,"packages":index.count,"skipped":index.skipped}),
    )?)
}
pub fn clear_registry() { FILES.lock().unwrap().clear(); }
fn register(files: BTreeMap<String, PathBuf>, main: bool) {
    let mut registry = FILES.lock().unwrap();
    registry.retain(|id, _| id.starts_with(MAIN_PREFIX) != main);
    registry.extend(files);
}

// Keep each unpacked folder distinct even when PC/Mac versions share a song code.
pub fn folder_catalog() -> Result<Vec<u8>> {
    let root=&crate::config::get().rocksmith.songs_folder;
    let folders = fs::read_dir(root)
        .map_err(|e| anyhow::anyhow!("Cannot open {}. Choose the song folder in Settings > Rocksmith and rescan. {e}",root.display()))?;
    let mut files = BTreeMap::new();
    let mut items = BTreeMap::new();
    let mut count = 0;
    for folder in folders.flatten() {
        if !folder.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        count += 1;
        let dir = folder.path();
        let label = folder.file_name().to_string_lossy().into_owned();
        let mut local = Index::default();
        let manifests = dir.join("manifests");
        if manifests.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            local.scan(&manifests, 0);
        }
        if local.files.is_empty() {
            items.insert(
                format!("{MAIN_PREFIX}{label}"),
                json!({"folder":label,"paths":[dir]}),
            );
        }
        for (code, manifest) in local.files {
            let id = format!("{MAIN_PREFIX}{label}/{code}");
            let mut row = local.items.remove(&code).unwrap();
            row["folder"] = json!(label);
            items.insert(id.clone(), row);
            files.insert(id, manifest);
        }
    }
    register(files, true);
    Ok(serde_json::to_vec(
        &json!({"items":items,"roots":[root],"folders":count}),
    )?)
}
#[test]
fn companion_keys() {
    assert_eq!(key("Track_NA_p"), key("track_na"));
    assert_eq!(key("TRACK_m"), key("track"))
}
