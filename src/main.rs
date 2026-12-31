use anyhow::{Context, Result, ensure};
use charon_audio::{Separator, SeparatorConfig};
use serde_json::json;
use std::{
    io::{Cursor, Read},
    process::Command,
};
use tiny_http::{Header, Method, Request, Response, Server};

fn pitch(x: &[f32]) -> u8 {
    // YIN cumulative mean normalized difference at 4410 Hz.
    let mut d = [1f32; 122];
    let mut sum = 0.;
    for lag in 1..122 {
        let v: f32 = (0..240).map(|i| (x[i] - x[i + lag]).powi(2)).sum();
        sum += v;
        d[lag] = v * lag as f32 / sum.max(1e-12);
    }
    let Some(i) = (13..120).find(|&i| d[i] < 0.23 && d[i] <= d[i - 1] && d[i] < d[i + 1]) else {
        return 0;
    };
    let lag = i as f32 + 0.5 * (d[i - 1] - d[i + 1]) / (d[i - 1] + d[i + 1] - 2. * d[i]).max(1e-9);
    let m = (69. + 12. * (4410. / lag / 440.).log2()).round() as u8;
    if (28..=67).contains(&m) { m } else { 0 }
}
fn analyze(b: &[f32]) -> serde_json::Value {
    let x: Vec<f32> = b
        .chunks_exact(10)
        .map(|s| s.iter().sum::<f32>() / 10.)
        .collect();
    let energy: Vec<f32> = x
        .windows(362)
        .step_by(44)
        .map(|w| (w.iter().map(|v| v * v).sum::<f32>() / 362.).sqrt())
        .collect();
    let floor = (energy.iter().copied().fold(0., f32::max) * 0.035).max(0.0005);
    let p: Vec<_> = x
        .windows(362)
        .step_by(44)
        .zip(&energy)
        .map(|(w, &e)| if e > floor { pitch(w) } else { 0 })
        .collect();
    let mut notes = vec![];
    let (mut start, mut key) = (0, 0);
    let sec = |i: usize| (i * 44 + 140) as f32 / 4410.;
    for i in 0..=p.len() {
        let k = p.get(i).copied().unwrap_or(0);
        let attack = i >= 12
            && i + 3 < p.len()
            && i - start > 14
            && energy[i] > floor
            && energy[i] > energy[i - 4] * 1.45
            && energy[i - 1] <= energy[i - 5] * 1.45;
        if i == p.len()
            || ((k != key || attack) && i + 4 <= p.len() && p[i..i + 4].iter().all(|&v| v == k))
        {
            if key != 0 && i - start >= 6 {
                notes.push((sec(start), sec(i), key));
            }
            start = i;
            key = k;
        }
    }
    // Pick the pulse and phase with the most aligned bass attacks.
    let (mut bpm, mut phase, mut best) = (100., 0., 0.);
    for n in 65..=180 {
        let f = n as f32 / 60.;
        let (s, c) = notes.iter().fold((0., 0.), |(s, c), &(t, _, _)| {
            let (a, b) = (t * f * std::f32::consts::TAU).sin_cos();
            (s + a, c + b)
        });
        let score = s.hypot(c) / (1. + 0.001 * (n as f32 - 105.).abs());
        if score > best {
            best = score;
            bpm = n as f32;
            phase = s.atan2(c) / (f * std::f32::consts::TAU);
        }
    }
    json!({"notes":notes,"bpm":bpm,"phase":phase})
}
fn process(req: &mut Request, gpu: bool) -> Result<Vec<u8>> {
    let ext = req
        .url()
        .strip_prefix("/split/")
        .context("Invalid path")?
        .to_owned();
    ensure!(
        ["mp3", "flac", "wav", "m4a", "ogg", "aac", "aiff"].contains(&ext.as_str()),
        "Unsupported file type"
    );
    let size = req.body_length().context("Missing file size")?;
    ensure!(
        size > 0 && size <= config::get().imports.audio_mb*1_000_000,
        "Choose a file up to {} MB",config::get().imports.audio_mb
    );
    let mut file = tempfile::Builder::new()
        .suffix(&format!(".{ext}"))
        .tempfile()?;
    std::io::copy(&mut req.as_reader().take(size as u64), file.as_file_mut())?;
    separate(file.path(), None, gpu)
}
fn cuda_stems(path: &std::path::Path) -> Result<(Vec<f32>, Vec<f32>)> {
    let settings=config::get();
    let root=&settings.paths.gpu_folder;
    ensure!(settings.has_gpu_addon(), "Missing GPU add-on. Run setup again or extract the matching CUDA ZIP beside LowKey.exe.");
    let native=settings.cuda_dir()
        .context("Set paths.cuda_libraries in LowKey.json to the folder containing cudnn64_8.dll and cublas64_12.dll, then restart LowKey.")?;
    let dir = tempfile::tempdir()?;
    let output = dir.path().join("stems.f32");
    let paths = std::env::var_os("PATH").unwrap_or_default();
    let libs = std::env::join_paths(
        [root.clone(), native]
            .into_iter()
            .chain(std::env::split_paths(&paths)),
    )?;
    let status = Command::new(root.join("lowkey-cuda.exe"))
        .current_dir(root)
        .env("ORT_DYLIB_PATH", root.join("onnxruntime.dll"))
        .env("PATH", libs)
        .arg(path.canonicalize()?)
        .arg(&output)
        .arg(&settings.paths.gpu_model)
        .arg(settings.separation.threads.to_string())
        .arg(settings.separation.shifts.to_string())
        .status()?;
    ensure!(status.success(), "CUDA worker failed ({status})");
    let raw = std::fs::read(output)?;
    ensure!(
        !raw.is_empty() && raw.len() % 8 == 0,
        "Incomplete GPU output"
    );
    let mut bass = Vec::with_capacity(raw.len() / 8);
    let mut band = Vec::with_capacity(raw.len() / 8);
    for pair in raw.chunks_exact(8) {
        bass.push(f32::from_le_bytes(pair[..4].try_into()?));
        band.push(f32::from_le_bytes(pair[4..].try_into()?));
    }
    Ok((bass, band))
}
type StemPair = (Vec<f32>, Vec<f32>, &'static str);
fn run_separator(path: &std::path::Path, gpu: bool) -> Result<StemPair> {
    Ok(if gpu {
        println!("Trying NVIDIA CUDA for stem separation...");
        match cuda_stems(path) {
            Ok((b, a)) => (b, a, "NVIDIA CUDA"),
            Err(e) => {
                eprintln!("GPU unavailable: {e}. Retrying on CPU.");
                let (b, a) = cpu_stems(path)?;
                (b, a, "CPU fallback")
            }
        }
    } else {
        let (b, a) = cpu_stems(path)?;
        (b, a, "CPU")
    })
}
fn power(samples: &[f32]) -> f64 {
    samples.iter().map(|&s| f64::from(s).powi(2)).sum::<f64>() / samples.len().max(1) as f64
}
fn weak_bass(bass: &[f32], band: &[f32]) -> bool {
    let backing = power(band);
    backing > 1e-8 && power(bass) < backing * 0.002
}
// Hard-panned recordings can leave the model's bass channel almost empty.
// Retry with the same mix on both channels, retaining timing and both sides.
fn centered_retry(path: &std::path::Path, gpu: bool) -> Result<Option<StemPair>> {
    let dir = tempfile::tempdir()?;
    let wav = dir.path().join("center.wav");
    {
        let input = charon_audio::AudioFile::read(path)?;
        if input.channels() != 2 || input.data.row(0) == input.data.row(1) {
            return Ok(None);
        }
        let mut writer = hound::WavWriter::create(
            &wav,
            hound::WavSpec {
                channels: 2,
                sample_rate: input.sample_rate,
                bits_per_sample: 32,
                sample_format: hound::SampleFormat::Float,
            },
        )?;
        for s in input.to_mono() {
            writer.write_sample(s)?;
            writer.write_sample(s)?;
        }
        writer.finalize()?;
    }
    Ok(Some(run_separator(&wav, gpu)?))
}
fn separate(
    path: &std::path::Path,
    score: Option<serde_json::Value>,
    gpu: bool,
) -> Result<Vec<u8>> {
    let now = std::time::Instant::now();
    let (mut bass, mut band, mut engine) = run_separator(path, gpu)?;
    let mut centered = false;
    if weak_bass(&bass, &band) {
        println!("Very quiet bass. Checking a centered mix...");
        match centered_retry(path, engine == "NVIDIA CUDA") {
            Ok(Some((b, a, device)))
                if b.len() == bass.len()
                    && a.len() == band.len()
                    && power(&b) > 4. * power(&bass)
                    && !weak_bass(&b, &a)
                    && power(&a) > 0.1 * power(&band) =>
            {
                bass = b;
                band = a;
                engine = device;
                centered = true;
            }
            Err(e) => eprintln!("Keeping the original separation: {e}"),
            _ => {}
        }
    }
    println!(
        "Separation complete on {engine} in {:.1}s",
        now.elapsed().as_secs_f64()
    );
    let mut meta = score.unwrap_or_else(|| analyze(&bass));
    meta["engine"] = json!(engine);
    meta["centered"] = json!(centered);
    meta["weakBass"] = json!(weak_bass(&bass, &band));
    encode_track(meta, &bass, band)
}
#[test]
fn detect_weak_bass() {
    assert!(weak_bass(&[0.001; 20], &[0.1; 20]));
    assert!(!weak_bass(&[0.025; 20], &[0.1; 20]));
    assert!(!weak_bass(&[0.; 20], &[0.; 20]));
}
fn cpu_stems(path: &std::path::Path) -> Result<(Vec<f32>, Vec<f32>)> {
    let mut config = SeparatorConfig::htdemucs(&config::get().paths.cpu_model)
        .with_shifts(config::get().separation.shifts)
        .with_progress(true);
    config.model.onnx.intra_threads = Some(config::get().separation.threads);
    let sep = Separator::new(config)?;
    let stems = sep.separate_file(path)?;
    println!("Analyzing bass notes and preparing the library entry...");
    let mono = |name| {
        stems
            .get(name)
            .unwrap()
            .to_mono()
            .into_iter()
            .collect::<Vec<f32>>()
    };
    let bass = mono("bass");
    let mut band = mono("drums");
    for name in ["other", "vocals"] {
        for (v, w) in band.iter_mut().zip(mono(name)) {
            *v += w
        }
    }
    Ok((bass, band))
}
fn encode_track(meta: serde_json::Value, bass: &[f32], band: Vec<f32>) -> Result<Vec<u8>> {
    let meta = meta.to_string();
    let mut out = Vec::with_capacity(4 * bass.len() + meta.len() + 48);
    out.extend((meta.len() as u32).to_le_bytes());
    out.extend(meta.as_bytes());
    let mut wav = Cursor::new(Vec::new());
    let mut writer = hound::WavWriter::new(
        &mut wav,
        hound::WavSpec {
            channels: 2,
            sample_rate: 44100,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )?;
    for (&a, b) in bass.iter().zip(band) {
        for s in [a, b] {
            writer.write_sample((s * 32767.) as i16)?;
        }
    }
    writer.finalize()?;
    out.extend(wav.into_inner());
    Ok(out)
}
mod library;
mod config;
mod preferences;
mod pulse;
mod artwork;
mod techniques;
mod rocksmith;
fn main() -> Result<()> {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--version")) {
        println!("LowKey {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    std::env::set_current_dir(std::env::current_exe()?.parent().unwrap())?;
    config::init()?;
    let server = Server::http(("127.0.0.1",config::get().startup.port)).map_err(|e| anyhow::anyhow!("{e}"))?;
    let addr = server.server_addr().to_string();
    println!("LowKey • http://{addr}\nKeep this window open while practicing. Close to stop.");
    if config::get().startup.open_browser && std::env::args().len() == 1 {
        Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", &format!("http://{addr}/")])
            .spawn()?;
    }
    for mut req in server.incoming_requests() {
        let header = |name: &str| {
            req.headers()
                .iter()
                .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name))
                .map(|h| h.value.to_string())
        };
        let mut status = 200;
        let (mime, data) = if header("host") != Some(addr.clone()) {
            status = 403;
            ("text/plain", vec![])
        } else if req.url() == "/" {
            (
                "text/html; charset=utf-8",
                include_bytes!("index.html").to_vec(),
            )
        } else if req.url() == "/studio.css" {
            ("text/css; charset=utf-8", include_bytes!("studio.css").to_vec())
        } else if req.url() == "/mark.png" {
            ("image/png",include_bytes!("../assets/mark.png").to_vec())
        } else if req.url() == "/favicon.ico" {
            ("image/x-icon",include_bytes!("../assets/LowKey.ico").to_vec())
        } else if req.url() == "/config.js" {
            ("text/javascript; charset=utf-8",config::get().client())
        } else if req.url() == "/preferences.js" {
            ("text/javascript; charset=utf-8",include_bytes!("preferences.js").to_vec())
        } else if req.url() == "/welcome.js" {
            ("text/javascript; charset=utf-8", include_bytes!("welcome.js").to_vec())
        } else if req.url() == "/meter.js" {
            ("text/javascript; charset=utf-8", include_bytes!("meter.js").to_vec())
        } else if req.url() == "/artwork.js" {
            ("text/javascript; charset=utf-8", include_bytes!("artwork.js").to_vec())
        } else if req.url() == "/companion.js" {
            ("text/javascript", include_bytes!("companion.js").to_vec())
        } else if req.url() == "/rocksmith.js" {
            (
                "text/javascript; charset=utf-8",
                include_bytes!("rocksmith.js").to_vec(),
            )
        } else if req.url() == "/pdf.min.mjs" {
            ("text/javascript", include_bytes!("../pdfjs/pdf.min.mjs").to_vec())
        } else if req.url() == "/pdf.worker.min.mjs" {
            ("text/javascript", include_bytes!("../pdfjs/pdf.worker.min.mjs").to_vec())
        } else if req.url() == "/pdf.js" {
            ("text/javascript", include_bytes!("pdf.js").to_vec())
        } else if req.url() == "/practice.js" {
            (
                "text/javascript; charset=utf-8",
                include_bytes!("practice.js").to_vec(),
            )
        } else if req.url() == "/music.otf" {
            ("font/otf", include_bytes!("../Bravura.otf").to_vec())
        } else if req.method() == &Method::Post && header("x-lowkey").as_deref() == Some("1") {
            if matches!(req.url(),"/art-search"|"/art-image") {
                std::thread::spawn(move || artwork::serve(req));
                continue;
            }
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if req.url().starts_with("/preferences/") { preferences::route(&mut req, &addr) } else if req.url()=="/first-run" { config::setup(&mut req) } else { library::route(&mut req) }
            }))
            .unwrap_or_else(|_| Err(anyhow::anyhow!("Processing failed. Try WAV or MP3.")))
            {
                Ok(v) => ("application/octet-stream", v),
                Err(e) => {
                    status = 400;
                    ("text/plain", format!("{e:#}").into_bytes())
                }
            }
        } else {
            status = 404;
            ("text/plain", vec![])
        };
        let _ = req.respond(
            Response::from_data(data)
                .with_status_code(status)
                .with_header(Header::from_bytes("X-Frame-Options", "DENY").unwrap())
                .with_header(Header::from_bytes("Cross-Origin-Resource-Policy", "same-origin").unwrap())
                .with_header(Header::from_bytes("Cache-Control", "no-store").unwrap())
                .with_header(Header::from_bytes("Content-Type", mime).unwrap()),
        );
    }
    Ok(())
}
#[test]
fn open_strings() {
    for m in [28, 33, 38, 43] {
        let f = 440. * 2f32.powf((m as f32 - 69.) / 12.);
        let x: Vec<_> = (0..44100)
            .map(|i| (i as f32 * 6.283185 * f / 44100.).sin())
            .collect();
        assert_eq!(analyze(&x)["notes"][0][2], m);
    }
}
mod sng;
