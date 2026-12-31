//! Read and validate the user's JSON. Relative locations are based on LowKey.exe.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, OnceLock, RwLock},
};

static CONFIG: OnceLock<RwLock<Arc<Config>>> = OnceLock::new();
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub rocksmith: Rocksmith,
    pub paths: Paths,
    pub separation: Separation,
    pub imports: Imports,
    pub practice: Practice,
    pub startup: Startup,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rocksmith {
    pub enabled: bool,
    pub songs_folder: PathBuf,
    pub reference_folders: Vec<PathBuf>,
    pub scan_depth: usize,
}
impl Default for Rocksmith {
    fn default() -> Self {
        Self {
            enabled: true,
            songs_folder: "Rocksmith".into(),
            reference_folders: vec!["References".into()],
            scan_depth: 16,
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Paths {
    pub library: PathBuf,
    pub guides: PathBuf,
    pub decoder: PathBuf,
    pub cpu_model: PathBuf,
    pub gpu_folder: PathBuf,
    pub gpu_model: PathBuf,
    pub cuda_libraries: Option<PathBuf>,
}
impl Default for Paths {
    fn default() -> Self {
        Self {
            library: "Library".into(),
            guides: "Guides".into(),
            decoder: "vgm/vgmstream-cli.exe".into(),
            cpu_model: "htdemucs.onnx".into(),
            gpu_folder: "gpu".into(),
            gpu_model: "core.onnx".into(),
            cuda_libraries: None,
        }
    }
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Separation {
    pub engine: String,
    pub threads: usize,
    pub shifts: usize,
}
impl Default for Separation {
    fn default() -> Self {
        Self {
            engine: "cuda".into(),
            threads: 6,
            shifts: 1,
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Imports {
    pub audio_mb: usize,
    pub pdf_mb: usize,
    pub pdf_pages: usize,
    pub find_album_art: bool,
}
impl Default for Imports {
    fn default() -> Self {
        Self {
            audio_mb: 150,
            pdf_mb: 25,
            pdf_pages: 60,
            find_album_art: true,
        }
    }
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Practice {
    pub view: String,
    pub rhythm: String,
    pub fingering: String,
    pub metronome: bool,
    pub count_in: bool,
    pub click_volume: u8,
    pub follow: bool,
    pub show_techniques: bool,
}
impl Default for Practice {
    fn default() -> Self {
        Self {
            view: "tab".into(),
            rhythm: "simple".into(),
            fingering: "auto".into(),
            metronome: false,
            count_in: false,
            click_volume: 55,
            follow: true,
            show_techniques: true,
        }
    }
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Startup {
    pub port: u16,
    pub open_browser: bool,
}
impl Default for Startup {
    fn default() -> Self {
        Self {
            port: 0,
            open_browser: true,
        }
    }
}

fn resolve(base: &Path, p: &Path) -> Result<PathBuf> {
    ensure!(!p.as_os_str().is_empty(), "Empty path in LowKey.json");
    #[cfg(windows)]
    let p = PathBuf::from(p.to_string_lossy().replace('/', "\\"));
    let result = base.join(p);
    ensure!(
        result.is_absolute(),
        "Specify a full path or a relative path"
    );
    Ok(result)
}
impl Config {
    pub fn parse(base: &Path, data: &str) -> Result<Self> {
        let mut c: Self = serde_json::from_str(data.trim_start_matches('\u{feff}'))?;
        let r = &mut c.rocksmith;
        r.songs_folder = resolve(base, &r.songs_folder)?;
        for p in &mut r.reference_folders {
            *p = resolve(base, p)?;
        }
        ensure!(
            (1..=64).contains(&r.scan_depth),
            "rocksmith.scan_depth must be 1–64"
        );
        let p = &mut c.paths;
        for path in [
            &mut p.library,
            &mut p.guides,
            &mut p.cpu_model,
            &mut p.gpu_folder,
            &mut p.decoder,
        ] {
            *path = resolve(base, path)?;
        }
        p.gpu_model = resolve(&p.gpu_folder, &p.gpu_model)?;
        if let Some(dir) = &mut p.cuda_libraries {
            *dir = resolve(base, dir)?;
        }
        let s = &c.separation;
        ensure!(
            matches!(s.engine.as_str(), "cuda" | "cpu"),
            "separation.engine must be cuda or cpu"
        );
        ensure!(
            (1..=256).contains(&s.threads),
            "separation.threads must be 1–256"
        );
        ensure!(
            (1..=32).contains(&s.shifts),
            "separation.shifts must be 1–32"
        );
        let i = &c.imports;
        ensure!(
            (1..=2000).contains(&i.audio_mb),
            "imports.audio_mb must be 1–2000"
        );
        ensure!(
            (1..=200).contains(&i.pdf_mb),
            "imports.pdf_mb must be 1–200"
        );
        ensure!(
            (1..=500).contains(&i.pdf_pages),
            "imports.pdf_pages must be 1–500"
        );
        let v = &c.practice;
        ensure!(
            matches!(v.view.as_str(), "tab" | "both" | "staff"),
            "practice.view must be tab, both or staff"
        );
        ensure!(
            matches!(v.rhythm.as_str(), "simple" | "detail"),
            "practice.rhythm must be simple or detail"
        );
        ensure!(
            matches!(v.fingering.as_str(), "auto" | "low" | "fretted" | "fifth"),
            "Unknown practice.fingering"
        );
        ensure!(v.click_volume <= 100, "practice.click_volume must be 0–100");
        Ok(c)
    }
    fn load(base: &Path) -> Result<Self> {
        let file = base.join("LowKey.json");
        let data = match fs::read_to_string(&file) {
            Ok(data) => data,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                eprintln!(
                    "{} not created yet. Choose preferences in the setup wizard.",
                    file.display()
                );
                "{}".into()
            }
            Err(e) => return Err(e.into()),
        };
        Self::parse(base, &data).with_context(|| format!("Check {}", file.display()))
    }
    pub fn client(&self) -> Vec<u8> {
        let ui = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"rocksmithEnabled":self.rocksmith.enabled,"rocksmith":self.rocksmith.songs_folder,"engine":self.separation.engine,
       "practice":self.practice,"imports":self.imports,
       "firstRun":!Path::new("LowKey.json").exists(), "hardware":self.hardware()});
        format!("const lowkeyConfig={ui};").into_bytes()
    }
}
pub fn init() -> Result<()> {
    let c = Config::load(&std::env::current_dir()?)?;
    CONFIG
        .set(RwLock::new(Arc::new(c)))
        .map_err(|_| anyhow::anyhow!("Configuration already loaded"))
}
pub fn get() -> Arc<Config> {
    CONFIG
        .get_or_init(|| {
            RwLock::new(Arc::new(
                Config::load(&std::env::current_dir().unwrap()).expect("LowKey configuration"),
            ))
        })
        .read()
        .unwrap()
        .clone()
}
pub fn apply(c: Config) {
    *CONFIG.get().unwrap().write().unwrap() = Arc::new(c);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portable_example() {
        let root = std::env::current_dir().unwrap();
        let config = Config::parse(&root, include_str!("../LowKey.example.json")).unwrap();
        assert_eq!(config.rocksmith.songs_folder, root.join("Rocksmith"));
        assert_eq!(config.paths.library, root.join("Library"));
        assert!(config.paths.cuda_libraries.is_none());
    }
    #[test]
    fn relative_paths() {
        let root = std::env::current_dir().unwrap();
        let c=Config::parse(&root,r#"{"paths":{"gpu_folder":"accelerator","library":"My songs"},"rocksmith":{"songs_folder":"charts"}}"#).unwrap();
        assert_eq!(c.paths.library, root.join("My songs"));
        assert_eq!(c.rocksmith.songs_folder, root.join("charts"));
        assert_eq!(c.paths.gpu_model, root.join("accelerator/core.onnx"));
        assert_eq!(c.separation.threads, 6);
    }
    #[test]
    fn invalid_settings() {
        let root = std::env::current_dir().unwrap();
        for text in [
            r#"{"practice":{"click_volume":150}}"#,
            r#"{"paths":{"libary":"oops"}}"#,
            r#"{"separation":{"threads":0}}"#,
            r#"{"imports":{"pdf_mb":0}}"#,
        ] {
            assert!(Config::parse(&root, text).is_err());
        }
    }
}

fn has_cuda_libraries(dir: &Path) -> bool {
    dir.is_absolute()
        && ["cudnn64_8.dll", "cublas64_12.dll"]
            .iter()
            .all(|name| dir.join(name).is_file())
}

impl Config {
    pub fn cuda_dir(&self) -> Option<PathBuf> {
        let configured = std::env::var_os("LOWKEY_CUDA_LIB")
            .or_else(|| std::env::var_os("BASSROOM_CUDA_LIB"))
            .map(PathBuf::from)
            .or_else(|| self.paths.cuda_libraries.clone());
        if let Some(dir) = configured {
            return has_cuda_libraries(&dir).then_some(dir);
        }
        // CUDA_PATH may point to an older toolkit on a multi-version machine.
        let mut versions: Vec<_> = std::env::vars_os()
            .filter_map(|(key, val)| {
                let minor = key
                    .to_str()?
                    .to_ascii_uppercase()
                    .strip_prefix("CUDA_PATH_V12_")?
                    .parse::<u16>()
                    .ok()?;
                Some((minor, PathBuf::from(val)))
            })
            .collect();
        versions.sort_by_key(|(minor, _)| std::cmp::Reverse(*minor));
        std::env::var_os("CUDA_PATH")
            .map(PathBuf::from)
            .into_iter()
            .chain(versions.into_iter().map(|(_, path)| path))
            .map(|dir| dir.join("bin"))
            .find(|dir| has_cuda_libraries(dir))
    }
    pub fn has_gpu_addon(&self) -> bool {
        let paths = &self.paths;
        paths.gpu_model.is_file()
            && [
                "lowkey-cuda.exe",
                "onnxruntime.dll",
                "onnxruntime_providers_cuda.dll",
                "onnxruntime_providers_shared.dll",
            ]
            .iter()
            .all(|name| paths.gpu_folder.join(name).is_file())
    }
    fn hardware(&self) -> serde_json::Value {
        let paths = &self.paths;
        let app = std::env::current_dir().unwrap_or_default();
        let system =
            PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default()).join("System32");
        let cuda = self.cuda_dir().is_some();
        let addon = self.has_gpu_addon();
        serde_json::json!({
            "model":paths.cpu_model.is_file(), "directml":app.join("DirectML.dll").is_file(),
            "driver":system.join("nvcuda.dll").is_file(),"cuda":cuda,"addon":addon,
            "decoder":paths.decoder.is_file(), "curl":system.join("curl.exe").is_file()
        })
    }
}

// First run can set preferences only. Never accept executable or DLL locations from a browser.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Choices {
    view: String,
    engine: String,
    count_in: bool,
    metronome: bool,
    find_album_art: bool,
}

fn create_settings(base: &Path, choices: Choices) -> Result<Config> {
    use std::io::Write;
    let data = serde_json::json!({
        "practice":{"view":choices.view,"metronome":choices.metronome,"count_in":choices.count_in},
        "separation":{"engine":choices.engine},
        "imports":{"find_album_art":choices.find_album_art}
    });
    let text = serde_json::to_string_pretty(&data)?;
    let settings = Config::parse(base, &text)?;
    let mut temp = tempfile::NamedTempFile::new_in(base)?;
    temp.write_all(text.as_bytes())?;
    temp.as_file().sync_all()?;
    temp.persist_noclobber(base.join("LowKey.json")).context("Could not create LowKey.json. Check folder permissions or restart if the file already exists.")?;
    Ok(settings)
}

pub fn setup(req: &mut tiny_http::Request) -> Result<Vec<u8>> {
    use std::io::Read;
    ensure!(
        !Path::new("LowKey.json").exists(),
        "Already configured. Restart LowKey."
    );
    let mut bytes = Vec::new();
    req.as_reader().take(2049).read_to_end(&mut bytes)?;
    ensure!(bytes.len() <= 2048, "Setup request too large");
    let settings = create_settings(&std::env::current_dir()?, serde_json::from_slice(&bytes)?)?;
    apply(settings);
    Ok(b"{}".to_vec())
}

#[test]
fn first_run_validation_and_preservation() {
    let dir = tempfile::tempdir().unwrap();
    let choices = |v: &str| Choices {
        view: v.into(),
        engine: "cpu".into(),
        count_in: true,
        metronome: false,
        find_album_art: false,
    };
    assert!(create_settings(dir.path(), choices("invalid")).is_err());
    create_settings(dir.path(), choices("both")).unwrap();
    assert!(create_settings(dir.path(), choices("tab")).is_err());
    let saved = Config::load(dir.path()).unwrap();
    assert_eq!(saved.practice.view, "both");
    assert!(saved.practice.count_in && !saved.imports.find_album_art);
}
