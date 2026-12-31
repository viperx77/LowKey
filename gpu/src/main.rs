use anyhow::{Context, Result, ensure};
use charon_audio::{ExecutionProvider, ModelContract, Separator, SeparatorConfig};
use std::io::{BufWriter, Write};
fn main() -> Result<()> {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--version")) {
        println!("LowKey CUDA {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let mut args = std::env::args_os().skip(1);
    let input = args.next().context("Missing input")?;
    let output = args.next().context("Missing output")?;
    let model = args.next().context("Missing GPU model path")?;
    let mut number = || -> Result<usize> {
        Ok(args
            .next()
            .context("Missing separation setting")?
            .to_string_lossy()
            .parse()?)
    };
    let threads = number()?;
    let shifts = number()?;
    let mut config = SeparatorConfig::htdemucs_split(model)
        .with_shifts(shifts)
        .with_progress(true);
    if let ModelContract::DemucsSplit { time, spec_out, .. } = &mut config.model.contract {
        *time = "wave_stems".into();
        *spec_out = "spec_stems".into();
    }
    config.model.onnx.intra_threads = Some(threads);
    config.model.onnx.execution_provider = ExecutionProvider::Cuda;
    let sep = Separator::new(config)?;
    let stems = sep.separate_file(input)?;
    let mono = |name| stems.get(name).unwrap().to_mono();
    let bass = mono("bass");
    let mut band = mono("drums");
    for name in ["other", "vocals"] {
        band += &mono(name)
    }
    ensure!(
        bass.len() > 0 && bass.len() == band.len(),
        "Invalid stem lengths"
    );
    let mut out = BufWriter::new(std::fs::File::create(output)?);
    for (&a, &b) in bass.iter().zip(band.iter()) {
        ensure!(
            a.is_finite() && b.is_finite() && a.abs() < 8. && b.abs() < 8.,
            "Abnormal GPU output"
        );
        out.write_all(&a.to_le_bytes())?;
        out.write_all(&b.to_le_bytes())?;
    }
    out.flush()?;
    Ok(())
}
