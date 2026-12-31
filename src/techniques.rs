//! Estimate performance gestures from the isolated 44.1 kHz bass channel.
//! Each result is [slide into note, slide out of note, attack].
//! Slide signs are pitch direction in playback order. Attack 1 = slap, 2 = pop.
use serde_json::Value;
use std::path::Path;

pub fn open(path: &Path, mut data: Vec<u8>) -> Vec<u8> {
    let Some(header) = data.get(..4) else {
        return data;
    };
    let start = 4 + u32::from_le_bytes(header.try_into().unwrap()) as usize;
    let Some(wav) = data.get(start + 44..) else {
        return data;
    };
    let Ok(mut meta) = serde_json::from_slice::<Value>(&data[4..start]) else {
        return data;
    };
    let Some(notes) = meta["notes"].as_array() else {
        return data;
    };
    if meta["mixOnly"] == true {
        return data;
    }
    let cache = path.with_extension("tech1");
    let marks = std::fs::read(&cache)
        .ok()
        .and_then(|v| serde_json::from_slice::<Vec<[i8; 3]>>(&v).ok())
        .filter(|v| v.len() == notes.len())
        .unwrap_or_else(|| {
            let bass: Vec<_> = wav
                .chunks_exact(4)
                .map(|s| i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.)
                .collect();
            let times: Vec<_> = notes
                .iter()
                .map(|n| {
                    (
                        n[0].as_f64().unwrap_or_default() as f32,
                        n[1].as_f64().unwrap_or_default() as f32,
                        n[2].as_f64().unwrap_or_default() as f32,
                    )
                })
                .collect();
            let v = detect(&bass, &times);
            if let Ok(bytes) = serde_json::to_vec(&v) {
                let _ = crate::library::store(&cache, &bytes);
            }
            v
        });
    meta["techniques"] = serde_json::json!(marks);
    if !meta["chartBeats"].is_array(){
        meta["pulse"]=crate::pulse::cached(path,&data);
    }
    if let Ok(bytes) = serde_json::to_vec(&meta) {
        // Only amend this playback response. Leave the source track untouched.
        let len = bytes.len() as u32;
        data.splice(4..start, bytes);
        data[..4].copy_from_slice(&len.to_le_bytes());
    }
    data
}

// Sub-semitone pitch estimates every 10 ms. Reject low-energy and
// nonperiodic frames so an onset/noise burst cannot count as a slide.
fn contour(bass: &[f32]) -> Vec<f32> {
    let x: Vec<f32> = bass
        .chunks_exact(10)
        .map(|w| w.iter().sum::<f32>() / 10.)
        .collect();
    let gate = (x.iter().fold(0f32, |m, s| m.max(s.abs())) * 0.012).max(0.0003);
    x.windows(288)
        .step_by(44)
        .map(|w| {
            if w.iter().map(|v| v * v).sum::<f32>() < gate * gate * 288. {
                return 0.;
            }
            let mut d = [1f32; 133];
            let mut total = 0.;
            for lag in 1..133 {
                let mut sum = [0f32; 4];
                for i in (0..156).step_by(4) {
                    for k in 0..4 {
                        sum[k] += (w[i + k] - w[i + k + lag]).powi(2)
                    }
                }
                let diff = sum.iter().sum::<f32>();
                total += diff;
                d[lag] = diff * lag as f32 / total.max(1e-12);
                let j = lag - 1;
                if j >= 12 && d[j] < 0.26 && d[j] < d[j - 1] && d[j] <= d[lag] {
                    let period = j as f32
                        + 0.5 * (d[j - 1] - d[lag]) / (d[j - 1] + d[lag] - 2. * d[j]).max(1e-9);
                    return 69. + 12. * (4410. / period / 440.).log2();
                }
            }
            0.
        })
        .collect()
}

fn glide(curve: &[f32], edge: f32, pitch: f32, dir: i32) -> Option<(i8, i32)> {
    // Walk from a stable pitch towards the moving edge. Allow octave errors
    // in the transcription, but never accept a discontinuous pitch jump.
    let center = ((edge * 4410. - 120.) / 44.).round() as i32;
    let at = |i: i32| curve.get(i as usize).copied().unwrap_or_default();
    for offset in [-6, -4, -2, 0, 2] {
        let i = center + dir * offset;
        let anchor = at(i);
        let delta = anchor - pitch;
        if anchor == 0.
            || (delta - 12. * (delta / 12.).round()).abs() > 0.8
            || (anchor - at(i - dir)).abs() > 0.42
        {
            continue;
        }
        let mut prev = anchor;
        let mut travel = 0.;
        let mut moving = 0;
        let mut first = None;
        for step in 1..=18 {
            let j = i + dir * step;
            let p = at(j);
            let change = (prev - p).abs();
            if p == 0. || change > 1.65 {
                break;
            }
            if change > 0.14 {
                moving += 1;
                first.get_or_insert(j);
            }
            travel += change;
            prev = p;
            let span = p - anchor;
            if span.abs() >= 2.1 && moving >= 4 && span.abs() > travel * 0.84 {
                return Some(((span * dir as f32).signum() as i8, (first.unwrap() + j) / 2));
            }
        }
    }
    None
}

fn attack(bass: &[f32], t: f32, end: f32, m: f32) -> i8 {
    if end - t < 0.08 {
        return 0;
    }
    // Look for a very short broadband transient above the following pitched
    // sustain. First differences emphasize string contact and fret noise.
    let pos = |s: f32| ((s * 44100.) as usize).min(bass.len());
    let energy = |w: &[f32]| {
        let mut low = 0.;
        let mut high = 0.;
        for v in w.windows(2) {
            low += v[1] * v[1];
            high += (v[1] - v[0]).powi(2)
        }
        let n = w.len().max(1) as f32;
        ((low / n).sqrt(), (high / n).sqrt())
    };
    let mut peak = (0f32, 0f32);
    let mut index = 0;
    for (i, w) in bass[pos(t - 0.046)..pos(t + 0.036)]
        .chunks_exact(176)
        .enumerate()
    {
        let a = energy(w);
        if a.1 > peak.1 {
            peak = a;
            index = i
        }
    }
    let hit = pos(t - 0.046) + index * 176;
    let tail = pos(end.min(t + 0.125));
    if hit + 1800 >= tail {
        return 0;
    }
    let (body, bright) = energy(&bass[hit + 1200..tail]);
    let (_, before) = energy(&bass[hit.saturating_sub(1700)..hit.saturating_sub(360)]);
    if body < 0.001
        || peak.1 < 0.0015
        || peak.1 < bright * 4.
        || peak.1 < before * 3.
        || peak.1 < body * 0.085
        || peak.1 < peak.0 * 0.065
    {
        return 0;
    }
    // Estimate the register from the sustain when possible.
    if m >= 43. && peak.1 > body * 0.14 {
        2
    } else if m < 43. {
        1
    } else {
        0
    }
}

fn detect(bass: &[f32], notes: &[(f32, f32, f32)]) -> Vec<[i8; 3]> {
    let curve = contour(bass);
    let mut last = -100;
    let mut marks = vec![[0; 3]; notes.len()];
    for (k, &(t, e, m)) in notes.iter().enumerate() {
        if !(t.is_finite() && e.is_finite() && e > t && t >= 0.) {
            continue;
        }
        let register = curve
            .get(((t + 0.067) * 4410. / 44.) as usize)
            .copied()
            .filter(|&v| v > 0. && (v - m).abs() < 13.)
            .unwrap_or(m);
        marks[k][2] = attack(bass, t, e, register);
        for (side, edge, dir) in [(0, t, -1), (1, e, 1)] {
            if let Some((sign, frame)) = glide(&curve, edge, m, dir) {
                if frame > last + 8 {
                    marks[k][side] = sign;
                    last = frame;
                }
            }
        }
    }
    marks
}

#[cfg(test)]
mod tests {
    use super::*;
    // Isolated test signals only, no musical phrases.
    fn tone(pitch: impl Fn(f32) -> f32, hit: bool) -> Vec<f32> {
        let mut phase = 0f32;
        (0..44100)
            .map(|i| {
                let t = i as f32 / 44100.;
                phase += std::f32::consts::TAU * 440. * 2f32.powf((pitch(t) - 69.) / 12.) / 44100.;
                let snap = if hit && (8820..9020).contains(&i) {
                    0.18 * (i as f32 * 1.7).sin()
                } else {
                    0.
                };
                phase.sin() * 0.2 + snap
            })
            .collect()
    }
    #[test]
    fn slides() {
        for sign in [-1, 1] {
            let sound = tone(
                |t| {
                    45. + sign as f32
                        * 5.
                        * (((t - 0.10) / 0.14).clamp(0., 1.) - 1.
                            + ((t - 0.69) / 0.14).clamp(0., 1.))
                },
                false,
            );
            assert_eq!(detect(&sound, &[(0.24, 0.70, 45.)]), [[sign, sign, 0]]);
        }
    }
    #[test]
    fn contact_and_clean() {
        for (m, mark) in [(35., 1), (49., 2)] {
            let notes = [(0.2, 0.7, m)];
            assert_eq!(detect(&tone(|_| m, true), &notes), [[0, 0, mark]]);
            assert_eq!(detect(&tone(|_| m, false), &notes), [[0, 0, 0]]);
        }
        assert_eq!(detect(&vec![0.; 22050], &[(0.1, 0.4, 36.)]), [[0; 3]]);
    }
}
