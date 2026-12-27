use super::*;
/// Only lags up to 3 * 200 are used. Direct correlation avoids a full FFT
/// allocation and preserves the sub-frame interpolation of the original.
pub(super) fn beats(energy: &[f64]) -> (Vec<(usize, i32)>, Option<f64>) {
    let n = energy.len();
    let avg = mean(energy);
    let x: Vec<_> = energy.iter().map(|&a| a - avg).collect();
    let end = 201.min(n / 3);
    if end <= 60 {
        return (vec![], None);
    }
    let ac: Vec<f64> = (0..=3 * (end - 1))
        .map(|j| x[j..].iter().zip(&x).map(|(a, b)| a * b).sum())
        .collect();
    if ac[0] <= 1e-8 {
        return (vec![], None);
    }
    let prob: Vec<_> = (60..end)
        .map(|j| {
            let v = (ac[j] + 0.36 * ac[2 * j] + 0.20 * ac[3 * j]) / ac[0];
            v * (-0.5 * ((j as f64 / 100.).ln() / 0.62).powi(2)).exp()
        })
        .collect();
    let e = smooth(energy, 0.96);
    let best = argmax(&prob);
    if prob[best] < 0.065 {
        let m = mean(&e);
        let std = (e.iter().map(|v| (v - m).powi(2)).sum::<f64>() / n as f64).sqrt();
        return (
            peaks(&e, 54, f64::NEG_INFINITY, std)
                .into_iter()
                .map(|p| (5 * p, 65))
                .collect(),
            None,
        );
    }
    let j = best + 60;
    let denom = ac[j - 1] - 2. * ac[j] + ac[j + 1];
    let step = j as f64
        + if denom == 0. {
            0.
        } else {
            (0.5 * (ac[j - 1] - ac[j + 1]) / denom).clamp(-0.5, 0.5)
        };
    let mut distribution = [0.; 200];
    for (k, &v) in energy.iter().enumerate() {
        distribution[((k as f64 / step).fract() * 200.) as usize] += v
    }
    let start = (argmax(&smooth_mode(&distribution, 1.7, true)) as f64 + 0.5) * step / 200.;
    let mut ticks = vec![];
    for i in 0.. {
        let beat = start + i as f64 * step;
        if beat >= n as f64 {
            break;
        }
        let at = beat.round_ties_even() as usize;
        let l = at.saturating_sub(7);
        let weights: Vec<_> = (l..(at + 8).min(n))
            .map(|k| e[k] * (-0.5 * ((k as f64 - beat) / 4.2).powi(2)).exp())
            .collect();
        let anchor = l + argmax(&weights);
        let peak = percentile(&e[anchor.saturating_sub(340)..(anchor + 340).min(n)], 0.96);
        let trust = (e[anchor] / peak.max(0.02)).min(1.);
        let time = ((trust * anchor as f64 + (1. - trust) * beat) * 5.).round_ties_even();
        ticks.push((time as usize, (100. * trust).round_ties_even() as i32));
    }
    (ticks, Some((120000. / step).round_ties_even() / 10.))
}
