//! Plain little-endian Rocksmith 2014 bass chart reader.
//! Layout reference: https://github.com/sandiz/psarcjs/blob/master/src/sngparser.ts
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

struct Reader<'a>(&'a [u8]);
fn word(b: &[u8]) -> usize {
    u32::from_le_bytes(b[..4].try_into().unwrap()) as usize
}
fn float(b: &[u8]) -> f64 {
    f32::from_le_bytes(b[..4].try_into().unwrap()) as f64
}
impl<'a> Reader<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(len).context("Incomplete chart")?;
        self.0 = b;
        Ok(a)
    }
    fn count(&mut self) -> Result<usize> {
        let n = word(self.take(4)?);
        ensure!(n <= 500000, "Unsupported chart format");
        Ok(n)
    }
    fn block(&mut self, size: usize) -> Result<std::slice::ChunksExact<'a, u8>> {
        let n = self.count()?;
        Ok(self.take(n * size)?.chunks_exact(size))
    }
    fn skip(&mut self, size: usize) -> Result<()> {
        let _ = self.block(size)?;
        Ok(())
    }
}
pub struct Chart {
    pub beats: Vec<f64>,
    pub downbeats: Vec<usize>,
    pub notes: Vec<(f64, usize, usize, f64)>,
    pub chords: usize,
    pub parts: [Vec<Value>; 3],
    pub harmony: Vec<Value>,
}
pub fn parse(bytes: &[u8]) -> Result<Chart> {
    parse_part(bytes, false)
}
fn parse_part(bytes: &[u8], guitar: bool) -> Result<Chart> {
    let mut r = Reader(bytes);
    let mut beats = Vec::new();
    let mut downbeats = Vec::new();
    for b in r.block(16)? {
        if b[6..8] == [0, 0] {
            downbeats.push(beats.len());
        }
        let time = float(b);
        ensure!(
            time.is_finite() && time.abs() < 20000. && beats.last().is_none_or(|&last| last < time),
            "Invalid beat map"
        );
        beats.push(time)
    }
    ensure!(beats.len() >= 2, "Missing beat map");
    let phrases: Vec<_> = r.block(44)?.map(|p| word(&p[4..])).collect();
    let shapes: Vec<_> = r.block(72)?.collect();
    r.skip(2376)?;
    ensure!(r.count()? == 0, "Expected an instrument arrangement");
    let iterations: Vec<_> = r.block(24)?.collect();
    r.skip(16)?;
    for _ in 0..r.count()? {
        r.take(4)?;
        r.skip(4)?
    }
    for stride in [260, 260, 8, 8, 88] {
        r.skip(stride)?
    }
    let mut out = BTreeMap::new();
    let mut parts: [BTreeMap<u64, Value>; 3] = Default::default();
    let mut harmony = BTreeMap::new();
    let mut chords = 0;
    let levels = r.count()?;
    ensure!(levels <= 512, "Unsupported chart levels");
    for _ in 0..levels {
        let difficulty = word(r.take(4)?);
        for stride in [28, 12, 20, 20] {
            r.skip(stride)?
        }
        for _ in 0..r.count()? {
            let n = r.take(63)?;
            r.skip(12)?;
            let phrase = word(&n[28..]);
            let hard = phrases.get(phrase) == Some(&difficulty);
            let iteration = iterations.get(word(&n[32..]));
            let select =
                |i: usize| iteration.is_some_and(|it| word(&it[12 + 4 * i..]) == difficulty);
            if !hard && (guitar || (!select(0) && !select(1))) {
                continue;
            }
            let t = float(&n[12..]);
            let sustain = float(&n[55..]);
            if !t.is_finite() || !(0.0..20000.0).contains(&t) {
                continue;
            }
            let (mut s, mut fret) = (n[16] as usize, n[17] as usize);
            let key = (t * 1000.).round() as u64;
            if guitar {
                if let Some(shape) = shapes.get(word(&n[20..])) {
                    let name = label(&shape[40..]);
                    if !name.is_empty() {
                        harmony.insert(key, json!([t, name]));
                    }
                }
                continue;
            }
            let mut extra = vec![];
            if s >= 4 {
                let Some(shape) = shapes.get(word(&n[20..])) else {
                    continue;
                };
                let shape = &shape[4..8];
                let Some(low) = shape.iter().position(|&f| f <= 24) else {
                    continue;
                };
                if hard {
                    chords += 1;
                }
                for (idx, &f) in shape.iter().enumerate().skip(low + 1) {
                    if f <= 24 {
                        extra.push([3 - idx, f as usize])
                    }
                }
                s = low;
                fret = shape[low] as usize;
            }
            if fret > 24 {
                continue;
            }
            for (i, map) in parts.iter_mut().enumerate() {
                let selected = if i == 2 { hard } else { select(i) };
                if selected {
                    map.entry(key).or_insert_with(|| {
                        json!([
                            t,
                            3 - s,
                            fret,
                            sustain.max(0.),
                            word(n),
                            n[46] as i8,
                            n[47] as i8,
                            extra
                        ])
                    });
                }
            }
            if hard {
                out.entry(key).or_insert((t, 3 - s, fret, sustain.max(0.)));
            }
        }
        for _ in 0..3 {
            r.skip(4)?
        }
    }
    ensure!(guitar || !out.is_empty(), "No bass notes in this chart");
    Ok(Chart {
        beats,
        downbeats,
        notes: out.into_values().collect(),
        chords,
        parts: parts.map(|p| p.into_values().collect()),
        harmony: harmony.into_values().collect(),
    })
}
fn label(b: &[u8]) -> String {
    String::from_utf8_lossy(b.split(|v| *v == 0).next().unwrap_or_default())
        .trim()
        .to_string()
}
#[path = "companion.rs"]
pub mod companion;
pub fn manifest(path: &Path) -> Result<Value> {
    ensure!(path.metadata()?.len() < 16_000_000, "Oversized manifest");
    let doc: Value = serde_json::from_slice(&fs::read(path)?)?;
    let a = &doc["Entries"]
        .as_object()
        .and_then(|x| x.values().next())
        .context("Missing entry")?["Attributes"];
    ensure!(
        a["ArrangementName"]
            .as_str()
            .is_some_and(|s| s.eq_ignore_ascii_case("bass")),
        "Not bass"
    );
    let tuning: Vec<_> = (0..4)
        .map(|i| a["Tuning"][format!("string{i}")].as_i64().unwrap_or(0))
        .rev()
        .collect();
    Ok(
        json!({"title":a["SongName"],"artist":a["ArtistName"],"bpm":a["SongAverageTempo"],"duration":a["SongLength"],"tuning":tuning,"expected":a["NotesHard"]}),
    )
}
pub fn paths(manifest: &Path) -> Result<(PathBuf, Option<PathBuf>)> {
    let dir = manifest
        .ancestors()
        .nth(3)
        .context("Missing song directory")?;
    let chart = dir
        .join("songs/bin/generic")
        .join(manifest.file_name().unwrap())
        .with_extension("sng");
    ensure!(chart.is_file(), "No plain .sng chart");
    let mut audio = vec![];
    if let Ok(entries) = dir.join("audio/windows").read_dir() {
        for e in entries.flatten() {
            if e.file_type()?.is_file()
                && e.path()
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("wem"))
            {
                audio.push((e.metadata()?.len(), e.path()))
            }
        }
    }
    audio.sort();
    let full = if audio.len() <= 2 {
        audio.pop().map(|v| v.1)
    } else {
        None
    };
    Ok((chart, full))
}
pub fn read(path: &Path) -> Result<Chart> {
    ensure!(path.metadata()?.len() < 32_000_000, "Oversized chart");
    parse(&fs::read(path)?)
}
#[test]
fn truncated() {
    assert!(parse(&[0; 4]).is_err());
    assert!(parse(&[255; 16]).is_err());
}
#[test]
#[ignore]
fn sample() -> Result<()> {
    let sample=crate::config::get().rocksmith.songs_folder.join("2minutes_p/manifests/songs_dlc_2minutes/2minutes_bass.json");
    let m=sample.as_path();
    let (p, w) = paths(m)?;
    let data = read(&p)?;
    println!(
        "{} beats, {} attacks, {} chords, audio {}",
        data.beats.len(),
        data.notes.len(),
        data.chords,
        w.is_some()
    );
    assert_eq!(
        data.notes.len(),
        manifest(m)?["expected"].as_f64().unwrap() as usize
    );
    Ok(())
}
// Keep the start time fixed. Some WEM files contain several seconds of silence
// beyond the manifest duration. Never discard audio just to fit a chart.
fn prepare_mix(
    path: &Path,
    expected: Option<f64>,
    last_attack: f64,
) -> Result<(charon_audio::AudioBuffer, usize)> {
    let header = hound::WavReader::open(path)?;
    let spec = header.spec();
    ensure!(
        (1..=2).contains(&spec.channels) && (8000..=192000).contains(&spec.sample_rate),
        "Unsupported recording format ({} channels, {} Hz).",
        spec.channels,
        spec.sample_rate
    );
    let seconds = header.duration() as f64 / spec.sample_rate as f64;
    ensure!(
        seconds > 0. && seconds < 1200.,
        "Invalid or oversized recording."
    );
    drop(header);
    let input = charon_audio::AudioFile::read(path)?;
    let target = expected.unwrap_or(seconds);
    let frames = (target * input.sample_rate as f64).round() as usize;
    let trim = seconds - target >= 6.
        && target > last_attack
        && frames < input.samples()
        && input
            .data
            .rows()
            .into_iter()
            .all(|row| row.iter().skip(frames).all(|v| v.abs() < 0.0001));
    ensure!(
        trim || (seconds - target).abs() < 6.,
        "Recording length ({seconds:.1} s) does not match the chart ({target:.1} s). Compare with your own recording instead."
    );
    let audio = if input.sample_rate == 44100 {
        input
    } else {
        input.resample(44100)?
    };
    let keep = if trim {
        ((target * 44100.).round() as usize).min(audio.samples())
    } else {
        audio.samples()
    };
    Ok((audio, keep))
}
fn stereo_mix(audio: &charon_audio::AudioBuffer, keep: usize, path: &Path) -> Result<()> {
    let mut writer = hound::WavWriter::create(
        path,
        hound::WavSpec {
            channels: 2,
            sample_rate: 44100,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )?;
    let left = audio.data.row(0);
    let right = audio.data.row(audio.channels() - 1);
    for (&l, &r) in left.iter().zip(right.iter()).take(keep) {
        for v in [l, r] {
            writer.write_sample((v * 32768.).round() as i16)?;
        }
    }
    writer.finalize()?;
    Ok(())
}
pub fn import(path: &Path, split: bool, gpu: bool) -> Result<Vec<u8>> {
    use std::process::Command;
    let info = manifest(path)?;
    let (chart, audio) = paths(path)?;
    let audio = audio.context(
        "No single full-length WEM was found. Compare this chart with your recording instead.",
    )?;
    let data = read(&chart)?;
    let dir = tempfile::tempdir()?;
    let wav = dir.path().join("mix.wav");
    let decoder=&crate::config::get().paths.decoder;
    let result = Command::new(decoder)
        .arg("-i")
        .arg("-o")
        .arg(&wav)
        .arg(audio)
        .output()
        .context("Could not run the audio decoder. Open Settings > Rocksmith to install or select vgmstream.")?;
    ensure!(result.status.success(), "Could not decode this recording");
    let (mix, keep) = prepare_mix(
        &wav,
        info["duration"].as_f64(),
        data.notes.last().unwrap().0,
    )?;
    let duration = keep as f64 / 44100.;
    let bpm = info["bpm"].as_f64().unwrap_or(120.).clamp(35., 240.);
    let mut notes = vec![];
    let strings = [43, 38, 33, 28];
    for (i, &(t, s, f, sus)) in data.notes.iter().enumerate() {
        let pitch = strings[s] + info["tuning"][s].as_i64().unwrap_or(0) + f as i64;
        let next = data
            .notes
            .get(i + 1)
            .map_or(duration, |n| n.0)
            .min(duration);
        let end = (t + if sus > 0.02 {
            sus
        } else {
            (next - t).min(30. / bpm)
        })
        .min(next);
        if end > t {
            notes.push(json!([t, end, pitch, s, f]))
        }
    }
    ensure!(!notes.is_empty(), "No notes within audio duration");
    let score = json!({"bpm":bpm,"phase":0,"notes":notes,"chartBeats":data.beats,"mixOnly":!split,"chartTuning":info["tuning"],"chordCount":data.chords});
    if split {
        let stereo = dir.path().join("stereo.wav");
        stereo_mix(&mix, keep, &stereo)?;
        drop(mix);
        return crate::separate(&stereo, Some(score), gpu);
    }
    let band: Vec<f32> = mix.to_mono().into_iter().take(keep).collect();
    crate::encode_track(score, &vec![0.; band.len()], band)
}

#[test]
fn normalized_recordings() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let wav = dir.path().join("input.wav");
    for (rate, channels) in [(48000, 2), (44100, 2), (32000, 1)] {
        let mut w = hound::WavWriter::create(
            &wav,
            hound::WavSpec {
                channels,
                sample_rate: rate,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            },
        )?;
        for i in 0..rate * 9 {
            for _ in 0..channels {
                w.write_sample(if i == rate / 2 { 20000i16 } else { 0 })?;
            }
        }
        w.finalize()?;
        let (audio, keep) = prepare_mix(&wav, Some(1.), 0.5)?;
        assert_eq!(keep, 44100);
        let out = dir.path().join("stem-input.wav");
        stereo_mix(&audio, keep, &out)?;
        let r = hound::WavReader::open(out)?;
        assert_eq!(
            (r.duration(), r.spec().channels, r.spec().sample_rate),
            (44100, 2, 44100)
        );
        let peak = r
            .into_samples::<i16>()
            .step_by(2)
            .enumerate()
            .max_by_key(|(_, x)| x.as_ref().unwrap().unsigned_abs())
            .unwrap()
            .0;
        assert!(peak.abs_diff(22050) <= 1);
        assert!(prepare_mix(&wav, Some(0.25), 0.1).is_err());
        assert!(prepare_mix(&wav, Some(1.), 1.5).is_err());
    }
    Ok(())
}
