//! Local melody and beat extraction. One pitch frame = 10 ms, one onset frame = 5 ms.
mod features;
mod melody;
mod rhythm;
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

pub const RATE: usize = 16_000;
pub const MAX_SECONDS: usize = 720;
const N: usize = 221;
type Scores = [f32; N];
fn pitch(i: usize) -> f64 {
    39.0 + i as f64 * (39.2 - 39.0)
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Chart {
    pub notes: Vec<(usize, i32)>,
    pub beats: Vec<(usize, i32)>,
    pub bpm: Option<f64>,
    pub duration: f64,
}
impl Chart {
    pub fn valid(&self) -> bool {
        (3.0..=MAX_SECONDS as f64).contains(&self.duration)
            && (2..=12_002).contains(&self.notes.len())
            && self
                .notes
                .iter()
                .all(|&(t, p)| (t as f64) < self.duration * 100.0 && (0..=127).contains(&p))
            && self.notes.windows(2).all(|a| a[0].0 < a[1].0)
            && self.beats.iter().all(|&(ms, v)| {
                (ms as f64) <= self.duration * 1000.0 + 1.0 && (0..=100).contains(&v)
            })
            && self.beats.windows(2).all(|a| a[0].0 < a[1].0)
    }
}
#[cfg(any(test, not(target_arch = "wasm32")))]
pub fn analyze(raw: &[u8]) -> Result<Chart> {
    analyze_with_progress(raw, |_| {})
}

/// The optional observer receives stage progress only, never audio samples.
pub fn analyze_with_progress(raw: &[u8], progress: impl Fn(usize)) -> Result<Chart> {
    let len = raw.len() / 8;
    ensure!(len >= 3 * RATE, "音频过短，请使用至少 3 秒的音乐。");
    ensure!(
        len <= MAX_SECONDS * RATE,
        "当前支持最长 12 分钟，请选取一段后重试。"
    );
    let mut mid = Vec::with_capacity(len);
    let mut side = Vec::with_capacity(len);
    let mut peak = 0f32;
    for c in raw.chunks_exact(8) {
        let l = f32::from_le_bytes(c[..4].try_into()?);
        let r = f32::from_le_bytes(c[4..].try_into()?);
        ensure!(l.is_finite() && r.is_finite(), "音频含无效采样。");
        peak = peak.max(l.abs()).max(r.abs());
        mid.push(0.5 * (l + r));
        side.push(0.5 * (l - r));
    }
    ensure!(peak >= 1e-5, "这段声音接近静音，请确认音频文件。");
    if !(0.3..=2.0).contains(&peak) {
        for x in mid.iter_mut().chain(&mut side) {
            *x *= 0.9 / peak
        }
    }
    let stddev = |x: &[f32]| {
        let m = x.iter().map(|&v| v as f64).sum::<f64>() / len as f64;
        (x.iter().map(|&v| (v as f64 - m).powi(2)).sum::<f64>() / len as f64).sqrt()
    };
    if stddev(&mid) < 0.08 * stddev(&side) {
        std::mem::swap(&mut mid, &mut side)
    }
    let energy = features::onsets(&mid);
    let (scores, center, flux) = features::spectra(&mid, &side, &progress);
    let notes = melody::segments(&scores, &center, &flux, &energy, &progress)?;
    let (beats, bpm) = rhythm::beats(&energy);
    let chart = Chart {
        notes,
        beats,
        bpm,
        duration: len as f64 / RATE as f64,
    };
    ensure!(chart.valid(), "音频分析结果不完整，请更换音乐。");
    Ok(chart)
}

/// Choose the busiest 25 s window and its densest 2.8 s preview.
pub fn preview(chart: &Chart, specified: Option<f64>) -> Result<(Option<f64>, f64)> {
    const CLIP: f64 = 25.0;
    let events: Vec<_> = chart
        .notes
        .windows(2)
        .filter(|w| w[1].1 != w[0].1)
        .map(|w| w[1].0 as f64 / 100.)
        .collect();
    ensure!(
        !events.is_empty(),
        "没有可计分的音高变化，请换一首旋律较清晰的音乐。"
    );
    let start = if let Some(s) = specified {
        let t = format!("{s:.2}").parse::<f64>()?;
        ensure!(
            t >= 0. && t <= chart.duration - CLIP,
            "片段起点超出范围，请预留完整的 25 秒。"
        );
        Some(t)
    } else if chart.duration >= CLIP + 1. {
        let mut best = (0, 0.);
        for k in 0..=((chart.duration - CLIP + 0.00099) * 2.) as usize {
            let t = k as f64 * 0.5;
            let count =
                events.partition_point(|&v| v < t + CLIP) - events.partition_point(|&v| v < t);
            if count > best.0 {
                best = (count, t)
            }
        }
        Some(best.1)
    } else {
        None
    };
    let lo = start.unwrap_or(0.);
    let end = start.map(|v| v + CLIP).unwrap_or(chart.duration);
    let hits = &events[events.partition_point(|&v| v < lo)..events.partition_point(|&v| v < end)];
    ensure!(!hits.is_empty(), "这个片段没有音高变化，请调整片段起点。");
    let mut densest = (0, 0.);
    for (i, &t) in hits.iter().enumerate() {
        let count = hits.partition_point(|&v| v < t + 2.8) - i;
        if count > densest.0 {
            densest = (count, t)
        }
    }
    Ok((start, densest.1))
}
fn argmax(x: &[f64]) -> usize {
    (1..x.len()).fold(0, |best, i| if x[i] > x[best] { i } else { best })
}
fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len() as f64
}
fn reflect(i: isize, n: usize) -> usize {
    let j = i.rem_euclid(2 * n as isize) as usize;
    if j < n {
        j
    } else {
        2 * n - 1 - j
    }
}
fn kernel(sigma: f64) -> Vec<f64> {
    let r = (sigma * 4.0 + 0.5) as i32;
    let mut w: Vec<_> = (-r..=r)
        .map(|k| (-0.5 * (k as f64 / sigma).powi(2)).exp())
        .collect();
    let norm = w.iter().sum::<f64>();
    for a in &mut w {
        *a /= norm
    }
    w
}
fn smooth_mode(x: &[f64], sigma: f64, wrap: bool) -> Vec<f64> {
    let w = kernel(sigma);
    (0..x.len())
        .map(|i| {
            w.iter()
                .enumerate()
                .map(|(j, v)| {
                    let k = (i + j) as isize - (w.len() / 2) as isize;
                    let idx = if wrap {
                        k.rem_euclid(x.len() as isize) as usize
                    } else {
                        reflect(k, x.len())
                    };
                    v * x[idx]
                })
                .sum()
        })
        .collect()
}
fn smooth(x: &[f64], sigma: f64) -> Vec<f64> {
    smooth_mode(x, sigma, false)
}
// Half-sample reflection, including the asymmetric center for even windows.
fn uniform(x: &[f64], size: usize) -> Vec<f64> {
    let h = (size / 2) as isize;
    let at = |i: isize| x[reflect(i, x.len())];
    let mut sum = (0..size).map(|j| at(j as isize - h)).sum::<f64>();
    let mut y = Vec::with_capacity(x.len());
    for i in 0..x.len() as isize {
        y.push(sum / size as f64);
        sum += at(i + size as isize - h) - at(i - h)
    }
    y
}
fn local(x: &[f64], size: usize) -> Vec<f64> {
    let a = uniform(x, size);
    let b = uniform(&x.iter().map(|v| v * v).collect::<Vec<_>>(), size);
    (0..x.len())
        .map(|i| (x[i] - a[i]) / (b[i] - a[i] * a[i]).max(0.).sqrt().max(0.02))
        .collect()
}
fn percentile(x: &[f64], p: f64) -> f64 {
    let mut s = x.to_vec();
    s.sort_unstable_by(f64::total_cmp);
    let at = (s.len() - 1) as f64 * p;
    let j = at as usize;
    s[j] + (s[at.ceil() as usize] - s[j]) * at.fract()
}
/// Filter local maxima by height, then distance, then prominence on both sides.
fn peaks(x: &[f64], dist: usize, height: f64, prom: f64) -> Vec<usize> {
    let mut candidates = Vec::new();
    let mut i = 1;
    while i + 1 < x.len() {
        if x[i] >= height && x[i] > x[i - 1] {
            let mut j = i + 1;
            while j < x.len() && x[j] == x[i] {
                j += 1
            }
            if j < x.len() && x[j] < x[i] {
                candidates.push((i + j - 1) / 2)
            }
            i = j;
        } else {
            i += 1
        }
    }
    candidates.sort_by(|&a, &b| x[b].total_cmp(&x[a]).then(b.cmp(&a)));
    let mut taken = vec![false; x.len()];
    let mut out = Vec::new();
    for i in candidates {
        if taken[i] {
            continue;
        }
        taken[(i + 1).saturating_sub(dist)..(i + dist).min(x.len())].fill(true);
        let enough = |j: usize| x[i] - x[j] >= prom;
        if (0..i).rev().take_while(|&j| x[j] <= x[i]).any(enough)
            && (i + 1..x.len()).take_while(|&j| x[j] <= x[i]).any(enough)
        {
            out.push(i)
        }
    }
    out.sort_unstable();
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_silence() {
        assert!(analyze(&vec![0; RATE * 3 * 8]).is_err());
    }
    #[test]
    fn boundaries() {
        assert_eq!(uniform(&[1., 2., 3.], 2), [1., 1.5, 2.5]);
        assert_eq!(
            peaks(&[0., 1., 0., 4., 4., 0., 1., 0.], 3, 0.6, 0.5),
            [3, 6]
        );
    }
}
