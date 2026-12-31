//! Adaptive beat estimates for existing and newly separated tracks.
//! Work in 5 ms frames of interleaved 44.1 kHz PCM, leaving the source intact.
use serde_json::{Value, json};
use std::{fs, path::Path};
const HOP: usize = 220;
const FPS: f64 = 44100. / HOP as f64;

pub fn cached(track: &Path, bytes: &[u8]) -> Value {
    let cache = track.with_extension("pulse1");
    let Some(h) = bytes.get(..4) else {
        return Value::Null;
    };
    let start = 4 + u32::from_le_bytes(h.try_into().unwrap()) as usize;
    let Some(raw) = bytes.get(start + 44..) else {
        return Value::Null;
    };
    // Reuse existing estimates without re-separating the audio.
    let duration = raw.len() as f64 / (4. * 44100.);
    if let Ok(data) = fs::read(&cache) {
        if let Ok(mut result) = serde_json::from_slice::<Value>(&data) {
            align_boundaries(&mut result, duration);
            return result;
        }
    }
    let mut result = estimate(raw);
    align_boundaries(&mut result, duration);
    if let Ok(data) = serde_json::to_vec(&result) {
        let _ = crate::library::store(&cache, &data);
    }
    result
}

fn align_boundaries(pulse: &mut Value, duration: f64) {
    // An even kick pattern can give another beat a tiny advantage over beat
    // one. Prefer a pulse at the recording boundary when accent evidence is weak.
    if pulse["uncertain"] == true
        && pulse["beats"][0]
            .as_f64()
            .is_some_and(|t| (0.0..=0.05).contains(&t))
    {
        pulse["first"] = json!(0);
    }
    // The tracker can extrapolate a pulse into the last few frames. Treat
    // that as the end of the bar rather than starting a new measure and click.
    if let Some(last) = pulse
        .get_mut("beats")
        .and_then(Value::as_array_mut)
        .and_then(|b| b.last_mut())
    {
        if last
            .as_f64()
            .is_some_and(|t| (0.0..=0.025).contains(&(duration - t)))
        {
            *last = json!(duration);
        }
    }
}

fn estimate(raw: &[u8]) -> Value {
    let mut prev = 0.;
    let mut low = 0.;
    let mut env = [0f64; 4];
    let mut energy = Vec::new();
    let mut bass = Vec::new();
    for frame in raw.chunks_exact(HOP * 4) {
        let mut power = [0f64; 4];
        for p in frame.chunks_exact(4) {
            let a = i16::from_le_bytes([p[0], p[1]]) as f64;
            let b = i16::from_le_bytes([p[2], p[3]]) as f64;
            low += 0.019 * (b - low);
            for (v, s) in power.iter_mut().zip([a, low, b - low, b - prev]) {
                *v += s * s;
            }
            prev = b
        }
        let mut flux = [0.; 4];
        for k in 0..4 {
            let level = (power[k] / HOP as f64).sqrt();
            flux[k] = ((level + 35.) / (env[k] + 35.)).ln().clamp(0., 2.);
            env[k] = level.max(env[k] * 0.92);
        }
        energy.push(flux[0] * 0.55 + flux[1] * 0.9 + flux[2] + flux[3]);
        bass.push(flux[0] + flux[1])
    }
    track(&energy, &bass)
}

fn track(env: &[f64], low: &[f64]) -> Value {
    let n = env.len();
    if n < 1200 {
        return Value::Null;
    }
    let mean = env.iter().sum::<f64>() / n as f64;
    if mean < 0.0001 {
        return Value::Null;
    }
    let mut x = vec![0.; n];
    for i in 0..n {
        let win = &env[i.saturating_sub(3)..(i + 4).min(n)];
        x[i] = (win.iter().sum::<f64>() / (7. * mean) - 1.).clamp(0., 9.);
    }
    // Compare repeated attacks over multiple beats so isolated syncopations
    // and offbeat subdivisions do not dominate the tempo estimate.
    let mut corr = vec![0.; 820];
    let norm = x.iter().map(|v| v * v).sum::<f64>();
    if norm < 1e-6 {
        return Value::Null;
    }
    for lag in 48..corr.len() {
        corr[lag] = x.iter().zip(&x[lag..]).map(|(a, b)| a * b).sum::<f64>() / norm;
    }
    let mut best = 0.;
    let mut period = 0.;
    for q in 240..=800 {
        let l = q as f64 / 4.;
        let mut score = 0.;
        for (mult, w) in [(1., 1.), (2., 0.72), (3., 0.32), (4., 0.46)] {
            let i = (l * mult).round() as usize;
            score += w * corr[i - 2..=i + 2].iter().copied().fold(0., f64::max);
        }
        score *= (-0.84 * (l / 103.).ln().powi(2)).exp();
        if score > best {
            period = l;
            best = score
        }
    }
    if best < 0.13 {
        return Value::Null;
    }
    // Find the strongest continuous path, with a penalty for abruptly changing
    // pulse spacing. Carry that pulse through rests and quiet passages.
    let mut value = vec![0.; n];
    let mut link = vec![0; n];
    let lo = (period * 0.80) as usize;
    let hi = (period * 1.22) as usize;
    for i in 0..n {
        let mut v = 0.;
        for lag in lo..=hi.min(i) {
            let candidate = value[i - lag] - 155. * (lag as f64 / period - 1.).powi(2);
            if candidate > v {
                v = candidate;
                link[i] = lag
            }
        }
        value[i] = v + x[i] + 0.02;
    }
    let mut i = (n - period as usize..n)
        .max_by(|&a, &b| value[a].total_cmp(&value[b]))
        .unwrap();
    let mut path = vec![];
    loop {
        path.push(i);
        if link[i] == 0 {
            break;
        }
        i -= link[i]
    }
    path.reverse();
    if path.len() < 8 {
        return Value::Null;
    }
    let mut beats = vec![];
    let mut accent = vec![];
    for (k, &p) in path.iter().enumerate() {
        let window = p.saturating_sub(5)..(p + 6).min(n);
        let peak = window
            .clone()
            .max_by(|&a, &b| env[a].total_cmp(&env[b]))
            .unwrap();
        let smooth = if k > 0 && k + 1 < path.len() {
            (path[k - 1] + 2 * p + path[k + 1]) as f64 / 4.
        } else {
            p as f64
        };
        let point = if env[peak] > mean * 2. {
            smooth * 0.48 + peak as f64 * 0.52
        } else {
            smooth
        };
        beats.push(point / FPS);
        accent.push(window.map(|j| env[j] + low[j] * 1.4).sum::<f64>());
    }
    let bpm = 60. * (beats.len() - 1) as f64 / (beats.last().unwrap() - beats[0]);
    let avg = accent.iter().sum::<f64>() / accent.len() as f64;
    let mut start = 0;
    let mut count = 4;
    let mut strength = 0.;
    for m in [4, 3, 5, 7] {
        if accent.len() < m * 3 {
            continue;
        }
        let levels: Vec<_> = (0..m)
            .map(|j| {
                let s = accent[j..].iter().step_by(m);
                s.clone().sum::<f64>() / s.count() as f64
            })
            .collect();
        let (pos, &v) = levels
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap();
        let contrast = (v - avg) / avg.max(1e-6)
            - match m {
                4 => 0.,
                3 => 0.07,
                _ => 0.23,
            };
        if contrast > strength {
            strength = contrast;
            start = pos;
            count = m
        }
    }
    let at = |frac: f64| {
        beats
            .windows(2)
            .map(|pair| {
                let i = ((pair[0] + frac * (pair[1] - pair[0])) * FPS).round() as usize;
                x[i.saturating_sub(4)..(i + 5).min(n)]
                    .iter()
                    .copied()
                    .fold(0., f64::max)
            })
            .sum::<f64>()
            / beats.len() as f64
    };
    let triplets = (at(1. / 3.) + at(2. / 3.)) / 2.;
    let straight = at(0.5);
    // Repeated strong-weak pairs in a compound feel favor two dotted beats.
    let compound = triplets > straight * 1.65 && triplets > 0.18 * at(0.);
    if count == 4 && compound && strength > 0.15 {
        let a = accent[start..].iter().step_by(4);
        let b = accent[(start + 2) % 4..].iter().step_by(4);
        if (a.clone().sum::<f64>() / a.count() as f64 - b.clone().sum::<f64>() / b.count() as f64)
            .abs()
            < avg * 0.1
        {
            count = 2;
            start %= 2;
        }
    }
    let meter = if count <= 4 && compound {
        format!("{}/8", 3 * count)
    } else {
        format!("{count}/4")
    };
    json!({"beats":beats,"bpm":(bpm*100.).round()/100.,"first":start,"meter":meter,"uncertain":strength<0.12})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ambiguous_opening_and_pickups() {
        let mut sample = json!({"uncertain":true,"first":3,"beats":[0.,0.625,1.25,1.875,2.484]});
        align_boundaries(&mut sample, 2.5);
        assert_eq!(sample["first"], 0);
        assert_eq!(sample["beats"][4], 2.5);
        for (uncertain, at) in [(false, 0.), (true, 0.23)] {
            let mut pickup = json!({"uncertain":uncertain,"first":3,"beats":[at,0.75,1.25,1.875]});
            align_boundaries(&mut pickup, 2.5);
            assert_eq!(pickup["first"], 3);
        }
        align_boundaries(&mut Value::Null, 2.5);
    }

    #[test]
    fn synthetic() {
        for (bpm, meter) in [(120., 4), (97.5, 3), (145., 4), (82., 5), (110., 7)] {
            let mut frames = vec![0.; (FPS * 45.) as usize];
            for (k, i) in (0..)
                .map(|k| ((0.17 + k as f64 * 60. / bpm) * FPS).round() as usize)
                .take_while(|i| *i < frames.len())
                .enumerate()
                .collect::<Vec<_>>()
            {
                frames[i] = if k % meter == 0 { 2. } else { 1. }
            }
            let result = track(&frames, &frames);
            println!(
                "{bpm}/{meter} {} {} {}",
                result["bpm"], result["meter"], result["first"]
            );
            assert!((result["bpm"].as_f64().unwrap() - bpm).abs() < 0.6);
            assert_eq!(result["meter"], format!("{meter}/4"));
        }
    }
    #[test]
    fn compound_and_changing_tempo() {
        for beats in [2, 3, 4] {
            let mut frames = vec![0.; (FPS * 48.) as usize];
            for k in 0..80 {
                for sub in 0..3 {
                    let i = ((0.08 + (k as f64 + sub as f64 / 3.) * 0.6) * FPS).round() as usize;
                    frames[i] = if sub > 0 {
                        0.36
                    } else if k % beats == 0 {
                        2.
                    } else {
                        1.
                    };
                }
            }
            assert_eq!(track(&frames, &frames)["meter"], format!("{}/8", beats * 3));
        }
        let mut frames = vec![0.; 8500];
        let mut t = 0.12;
        for i in 0..80 {
            frames[(t * FPS).round() as usize] = 1.;
            t += if i < 40 { 0.5 } else { 0.54 };
        }
        let result = track(&frames, &frames);
        let beats = result["beats"].as_array().unwrap();
        let dt = |i: usize| (beats[i + 10].as_f64().unwrap() - beats[i].as_f64().unwrap()) / 10.;
        assert!((dt(10) - 0.5).abs() < 0.01 && (dt(50) - 0.54).abs() < 0.01);
        assert_eq!(track(&vec![0.; 3000], &vec![0.; 3000]), Value::Null);
    }
}
