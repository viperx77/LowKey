use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/LowKey.ico");
    println!("cargo:rerun-if-changed=assets/LowKey.rc");
    println!("cargo:rerun-if-env-changed=RC");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let compiler = env::var_os("RC")
        .map(PathBuf::from)
        .or_else(|| {
            let root = PathBuf::from(env::var_os("ProgramFiles(x86)")?).join("Windows Kits/10/bin");
            fs::read_dir(root)
                .ok()?
                .flatten()
                .map(|v| v.path().join("x64/rc.exe"))
                .filter(|p| p.is_file())
                .max()
        })
        .unwrap_or_else(|| PathBuf::from("rc.exe"));
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let output = out.join("LowKey.res");
    let version = env!("CARGO_PKG_VERSION");
    let numbers = format!("{},{},{},0", env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"), env!("CARGO_PKG_VERSION_PATCH"));
    let resource = fs::read_to_string("assets/LowKey.rc").unwrap()
        .replace("@VERSION_NUMBERS@", &numbers)
        .replace("@VERSION@", version);
    let source = out.join("LowKey.rc");
    fs::write(&source, resource).unwrap();
    let status = Command::new(compiler)
        .args(["/nologo", "/fo"])
        .arg(&output)
        .arg(source)
        .status()
        .expect("Install the Windows SDK or set RC to rc.exe");
    assert!(status.success(), "Failed to compile LowKey icon");
    println!("cargo:rustc-link-arg={}", output.display());
}
