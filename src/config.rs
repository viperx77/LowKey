//! Read the user's JSON once at startup. Relative locations are based on LowKey.exe.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};

static CONFIG: OnceLock<Config> = OnceLock::new();
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub rocksmith: Rocksmith,
    pub paths: Paths,
    pub separation: Separation,
    pub imports: Imports,
    pub practice: Practice,
    pub startup: Startup,
}
#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rocksmith {
    pub songs_folder: PathBuf,
    pub reference_folders: Vec<PathBuf>,
    pub scan_depth: usize,
}
impl Default for Rocksmith {
    fn default() -> Self {
        Self {
            songs_folder: "Rocksmith".into(),
            reference_folders: vec!["References".into()],
            scan_depth: 16,
        }
    }
}

#[derive(Debug, Deserialize)]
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
#[derive(Debug, Deserialize)]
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
#[derive(Debug, Deserialize)]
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
    fn parse(base: &Path, data: &str) -> Result<Self> {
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
                eprintln!("{} missing. Using portable defaults.", file.display());
                "{}".into()
            }
            Err(e) => return Err(e.into()),
        };
        Self::parse(base, &data).with_context(|| format!("Check {}", file.display()))
    }
    pub fn client(&self) -> Vec<u8> {
        let ui = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"rocksmith":self.rocksmith.songs_folder,"engine":self.separation.engine,
       "practice":self.practice,"imports":self.imports});
        format!("const lowkeyConfig={ui};").into_bytes()
    }
}
pub fn init() -> Result<()> {
    let c = Config::load(&std::env::current_dir()?)?;
    CONFIG
        .set(c)
        .map_err(|_| anyhow::anyhow!("Configuration already loaded"))
}
pub fn get() -> &'static Config {
    CONFIG.get_or_init(|| {
        Config::load(&std::env::current_dir().unwrap()).expect("LowKey configuration")
    })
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
