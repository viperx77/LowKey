use crate::{
    config::{self, Config},
    library::store,
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
};

fn read_config(base: &Path) -> Result<Value> {
    let data = match fs::read_to_string(base.join("LowKey.json")) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => "{}".into(),
        Err(e) => return Err(e.into()),
    };
    let c: Config = serde_json::from_str(data.trim_start_matches('\u{feff}'))?;
    Ok(serde_json::to_value(c)?)
}

fn snapshot(base: &Path) -> Result<Value> {
    let mut value = read_config(base)?;
    let c = Config::parse(base, &value.to_string())?;
    // Older versions store the library's quick-toggle separately.
    if let Some(art) = fs::read_to_string(c.paths.library.join("artwork.pref"))
        .ok()
        .and_then(|v| v.trim().parse::<bool>().ok())
    {
        value["imports"]["find_album_art"] = json!(art);
    }
    Ok(value)
}

fn windows(script: &str, data: &str) -> Result<String> {
    use std::os::windows::process::CommandExt;
    let exe = PathBuf::from(
        std::env::var_os("SystemRoot").context("Windows system directory unavailable")?,
    )
    .join("System32/WindowsPowerShell/v1.0/powershell.exe");
    // Never substitute browser input into PowerShell code.
    let output=Command::new(exe).creation_flags(0x08000000)
      .args(["-NoProfile","-NonInteractive","-STA","-Command",&format!("$ErrorActionPreference='Stop';[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false);{script}")])
      .env_remove("PSModulePath").env("LOWKEY_DIALOG_TEXT",data).output()?;
    ensure!(
        output.status.success(),
        "Windows could not complete this operation. {}",
        String::from_utf8_lossy(&output.stderr)
            .chars()
            .take(240)
            .collect::<String>()
    );
    Ok(String::from_utf8(output.stdout)?.trim_end().to_string())
}

fn browse(kind: &str) -> Result<String> {
    ensure!(
        matches!(kind, "folder" | "decoder" | "model"),
        "Unknown picker"
    );
    windows(
        r#"
Add-Type -AssemblyName System.Windows.Forms
$owner=New-Object Windows.Forms.Form
$owner.TopMost=$true
$owner.ShowInTaskbar=$false
$owner.Opacity=0
$owner.Show()
try {
 if($env:LOWKEY_DIALOG_TEXT -eq 'folder'){
   $dialog=New-Object Windows.Forms.FolderBrowserDialog
   $dialog.Description='Choose a folder for LowKey'
   $dialog.RootFolder='MyComputer'
   if($dialog.ShowDialog($owner) -eq 'OK'){$dialog.SelectedPath}
 } else {
   $dialog=New-Object Windows.Forms.OpenFileDialog
   $dialog.Filter=if($env:LOWKEY_DIALOG_TEXT -eq 'model'){'ONNX models|*.onnx'}else{'vgmstream CLI|vgmstream-cli.exe|Applications|*.exe'}
   if($dialog.ShowDialog($owner) -eq 'OK'){$dialog.FileName}
 }
}finally{$owner.Dispose()}"#,
        kind,
    )
}

fn install_decoder() -> Result<()> {
    ensure!(
        !Path::new("vgm").exists(),
        "The vgm folder already exists. Browse to an existing decoder instead."
    );
    let manifest: Value = serde_json::from_str(include_str!("../dependencies.json"))?;
    let item = &manifest["vgmstream-win64.zip"];
    let dir = tempfile::tempdir_in(".")?;
    let zip = dir.path().join("decoder.zip");
    let root = PathBuf::from(
        std::env::var_os("SystemRoot").context("Windows system directory unavailable")?,
    );
    let result = Command::new(root.join("System32/curl.exe"))
        .args(["-q", "-fsSL", "--proto", "=https", "--max-time", "90", "-o"])
        .arg(&zip)
        .arg(item["url"].as_str().context("Missing decoder URL")?)
        .status()?;
    ensure!(
        result.success(),
        "Could not download vgmstream. Check your connection or choose an existing decoder."
    );
    let hash = windows(
        "$sha=[Security.Cryptography.SHA256]::Create();[BitConverter]::ToString($sha.ComputeHash([IO.File]::ReadAllBytes($env:LOWKEY_DIALOG_TEXT))).Replace('-','')",
        &std::path::absolute(&zip)?.to_string_lossy(),
    )?;
    ensure!(
        hash.eq_ignore_ascii_case(item["sha256"].as_str().context("Missing checksum")?),
        "Decoder checksum mismatch. Nothing installed."
    );
    let dest = dir.path().join("vgm");
    zip::ZipArchive::new(fs::File::open(zip)?)?.extract(&dest)?;
    ensure!(
        dest.join("vgmstream-cli.exe").is_file(),
        "Missing decoder executable"
    );
    fs::rename(dest, "vgm")?;
    Ok(())
}

fn save(base: &Path, original: &Value, value: &Value) -> Result<()> {
    ensure!(
        &snapshot(base)? == original,
        "Settings changed elsewhere. Reopen Settings before saving."
    );
    let before = Config::parse(base, &original.to_string())?;
    let text = serde_json::to_string_pretty(value)?;
    let c = Config::parse(base, &text)?;
    if c.rocksmith.enabled && c.rocksmith.songs_folder != before.rocksmith.songs_folder {
        ensure!(
            c.rocksmith.songs_folder.is_dir(),
            "Rocksmith song folder not found. Choose the folder containing your song subfolders."
        );
    }
    let defaults = serde_json::to_value(Config::default())?;
    for (key, field) in [
        ("decoder", "Decoder"),
        ("cpu_model", "CPU model"),
        ("gpu_model", "GPU model"),
    ] {
        if original["paths"][key] != value["paths"][key]
            && value["paths"][key] != defaults["paths"][key]
        {
            let p = match key {
                "decoder" => &c.paths.decoder,
                "cpu_model" => &c.paths.cpu_model,
                _ => &c.paths.gpu_model,
            };
            ensure!(p.is_file(), "{field} file not found.");
        }
    }
    if before.paths.cuda_libraries != c.paths.cuda_libraries {
        if let Some(dir) = &c.paths.cuda_libraries {
            ensure!(
                dir.join("cudnn64_8.dll").is_file() && dir.join("cublas64_12.dll").is_file(),
                "Choose the folder containing both CUDA 12 and cuDNN 8 libraries, or leave it blank for automatic detection."
            );
        }
    }
    let mut changes = Vec::new();
    for key in ["decoder", "gpu_folder", "cuda_libraries"] {
        if original["paths"][key] != value["paths"][key] {
            let new = value["paths"][key].as_str().unwrap_or("Automatic");
            ensure!(!new.chars().any(char::is_control), "Invalid path");
            changes.push(format!("{key}: {new}"));
        }
    }
    if !changes.is_empty() {
        let answer = windows(
            r#"Add-Type -AssemblyName System.Windows.Forms
[Windows.Forms.MessageBox]::Show($env:LOWKEY_DIALOG_TEXT,'LowKey settings','YesNo','Warning','Button2','DefaultDesktopOnly').ToString()"#,
            &format!(
                "LowKey may run programs or load libraries from these locations. Only approve locations you trust.\n\n{}\n\nSave these changes?",
                changes.join("\n")
            ),
        )?;
        ensure!(answer == "Yes", "Path change cancelled. No settings saved.");
    }
    fs::create_dir_all(&c.paths.library).context("Cannot create the selected library folder")?;
    let path = base.join("LowKey.json");
    let pref = c.paths.library.join("artwork.pref");
    let old = fs::read(&pref).ok();
    if let Some(old) = old.as_ref() {
        if old.as_slice() != c.imports.find_album_art.to_string().as_bytes() {
            store(&pref, c.imports.find_album_art.to_string().as_bytes())?;
        }
    }
    if let Err(e) = store(&path, text.as_bytes()) {
        if let Some(bytes) = old {
            store(&pref, &bytes)?;
        }
        return Err(e);
    }
    config::apply(c);
    crate::rocksmith::clear_registry();
    Ok(())
}

pub fn route(req: &mut tiny_http::Request, addr: &str) -> Result<Vec<u8>> {
    let origin = format!("http://{addr}");
    ensure!(
        req.headers()
            .iter()
            .any(|h| h.field.equiv("Origin") && h.value.as_str() == origin),
        "Open Settings in the LowKey window."
    );
    let base = std::env::current_dir()?;
    let result = match req.url() {
        "/preferences/read" => {
            json!({"value":snapshot(&base)?,"defaults":Config::default(),"base":base})
        }
        "/preferences/folder" => json!(browse("folder")?),
        "/preferences/model" => json!(browse("model")?),
        "/preferences/decoder" => json!(browse("decoder")?),
        "/preferences/install-decoder" => {
            install_decoder()?;
            json!(true)
        }
        "/preferences/save" => {
            let mut bytes = Vec::new();
            req.as_reader().take(131073).read_to_end(&mut bytes)?;
            ensure!(bytes.len() <= 131072, "Settings too large");
            let data: Value = serde_json::from_slice(&bytes)?;
            save(&base, &data["original"], &data["value"])?;
            json!(true)
        }
        _ => anyhow::bail!("Unknown settings request"),
    };
    Ok(serde_json::to_vec(&result)?)
}
