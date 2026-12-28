use super::*;

/// Viterbi decoding with the original distance and octave penalties.
/// We keep a byte per predecessor rather than the whole transition history.
fn track(scores: &[Scores], progress: &impl Fn(usize)) -> (Vec<f64>, Vec<f64>) {
    let costs: Vec<Scores> = (0..N)
        .map(|i| {
            std::array::from_fn(|j| {
                let d = (pitch(i) - pitch(j)).abs() as f32;
                let mut c = 0.0;
                for (width, weight) in [
                    (0.36, 0.34),
                    (1.15, 0.95),
                    (2.5, 1.6),
                    (12., 4.8),
                    (19., 2.8),
                ] {
                    c += weight * (d / width).min(1.)
                }
                c + 5.0 * (-((d - 12.) / 0.6).powi(2)).exp()
            })
        })
        .collect();
    let mut last = [0f32; N];
    let mut paths = Vec::with_capacity(scores.len());
    for (index, row) in scores.iter().enumerate() {
        if index % scores.len().div_ceil(12) == 0 {
            progress(83 + index * 12 / scores.len());
        }
        let mut best = [f32::NEG_INFINITY; N];
        let mut prev = [0u8; N];
        for (k, cost) in costs.iter().enumerate() {
            let level = last[k];
            for j in 0..N {
                let v = level - cost[j];
                if v > best[j] {
                    prev[j] = k as u8;
                    best[j] = v
                }
            }
        }
        for j in 0..N {
            best[j] += row[j].clamp(-1., 6.)
        }
        let max = best.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        last = best.map(|v| v - max);
        paths.push(prev)
    }
    let n = scores.len();
    let mut p = vec![0.; n];
    let mut q = p.clone();
    let mut k = last.iter().position(|&v| v == 0.).unwrap_or_default();
    for i in (0..n).rev() {
        p[i] = pitch(k);
        q[i] = scores[i][k] as f64;
        k = paths[i][k] as usize;
    }
    (p, q)
}
fn diff(x: &[f64], i: usize, h: usize) -> f64 {
    x[(i + h).min(x.len() - 1)] - x[i.saturating_sub(h)]
}
fn weighted(p: &[f64], q: &[f64], a: usize, b: usize) -> f64 {
    let cut = usize::from(b - a > 5);
    let mut bins = [0f64; N];
    let mut total = 0.;
    for j in a + cut..b - cut {
        let w = q[j].clamp(0.2, 8.);
        bins[((p[j] - 39.) * 5.).round() as usize] += w;
        total += w;
    }
    let mut sum = 0.;
    for (k, w) in bins.iter().enumerate() {
        sum += w;
        if sum >= 0.5 * total {
            return pitch(k);
        }
    }
    p[a]
}

pub(super) fn segments(
    scores: &[Scores],
    center: &[f64],
    flux: &[f64],
    energy: &[f64],
    progress: &impl Fn(usize),
) -> Result<Vec<(usize, i32)>> {
    let (p, q) = track(scores, progress);
    let n = p.len();
    let collect = |f: &dyn Fn(usize) -> f64| (0..n).map(f).collect::<Vec<_>>();
    let sm = smooth(&p, 1.05);
    let vel = collect(&|i| diff(&sm, i, 2).abs());
    let filt = collect(&|i| {
        let mut a: [f64; 7] = std::array::from_fn(|j| p[reflect((j + i) as isize - 3, n)]);
        a.sort_unstable_by(f64::total_cmp);
        a[3]
    });
    let shift = collect(&|i| diff(&filt, i, 4).abs());
    let env = smooth(&collect(&|i| (0.5 + center[i]).max(0.01).ln()), 1.15);
    let dip = collect(&|i| {
        env[i.saturating_sub(5)..(i + 6).min(n)]
            .iter()
            .copied()
            .fold(env[i], f64::max)
            - env[i]
    });
    let novel = smooth(
        &local(flux, 100)
            .into_iter()
            .map(|v| v.clamp(-0.3, 3.2))
            .collect::<Vec<_>>(),
        0.68,
    );
    let rise = collect(&|i| diff(&env, i, 2).max(0.));
    let restart = collect(&|i| (2.75 * dip[i] + rise[i]).min(2.5));
    let change = smooth(
        &collect(&|i| 0.68 * vel[i].min(4.) + 0.32 * shift[i].min(4.)),
        0.6,
    );
    let strength =
        collect(&|i| change[i] + (0.23 * restart[i] + 0.095 * (novel[i] - 0.24).max(0.)).min(1.));
    let good: Vec<_> = (0..n).filter(|&i| q[i] > 1.1 && center[i] > 0.49).collect();
    ensure!(
        good.len() >= 10,
        "没有检测到足够清晰的主旋律，请换一段含旋律的音乐。"
    );
    let start = good[0];
    let end = good[good.len() - 1] + 1;
    let mut bounds = vec![start];
    bounds.extend(peaks(&strength, 6, 0.92, 0.28).into_iter().filter(|&t| {
        t > start + 6
            && t + 5 < end
            && (shift[t] > 0.74 || vel[t] > 0.80)
            && q[t - 3..t + 6].iter().any(|&v| v > 1.25)
    }));
    bounds.push(end);
    let attack_flux = smooth(
        &local(energy, 190)
            .into_iter()
            .map(|v| v.clamp(-0.4, 5.))
            .collect::<Vec<_>>(),
        1.,
    );
    let onset =
        collect(&|i| 0.5 * (novel[i] + attack_flux[(i * 2).min((attack_flux.len() - 1) / 2 * 2)]));
    let attack = collect(&|i| 0.48 * onset[i] + 0.65 * restart[i] + 0.25 * rise[i]);
    let repeats: Vec<_> = peaks(&attack, 7, 1.24, 0.52)
        .into_iter()
        .filter(|&t| {
            t > 6
                && t + 7 < n
                && q[t + 1..t + 7].iter().any(|&v| v > 1.65)
                && (restart[t] > 0.53 || onset[t] > 2.)
        })
        .collect();
    for _ in 0..3 {
        let mut keep = vec![start];
        for w in bounds.windows(3) {
            let (a, b, c) = (w[0], w[1], w[2]);
            if (weighted(&p, &q, a, b) - weighted(&p, &q, b, c)).abs() < 0.65 {
                continue;
            }
            if a != start
                && c - b <= 8
                && mean(&q[b..c]) < 1.55
                && percentile(&center[b..c], 0.5) < 2.25
            {
                continue;
            }
            keep.push(b)
        }
        keep.push(end);
        bounds = keep;
    }
    let mut notes: Vec<(usize, f64, f64)> = Vec::new();
    for (i, w) in bounds.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        let mut anchor = a;
        if i > 0 && b - a > 8 && a - bounds[i - 1] >= 8 {
            let strength: [f64; 7] =
                std::array::from_fn(|j| attack[a - 4 + j] - 0.24 * j.abs_diff(4) as f64);
            let at = a - 4 + argmax(&strength);
            if attack[at] > 1.36 && at < a + 2 {
                anchor = at
            }
        }
        if let Some(prev) = notes.last() {
            anchor = anchor.max(prev.0 + 6)
        }
        if anchor >= b {
            anchor = a
        }
        let mut roots = vec![anchor];
        let left = repeats.partition_point(|&t| t < a.max(anchor) + 8);
        for &t in &repeats[left..] {
            if t + 7 >= b {
                break;
            }
            if t >= roots[roots.len() - 1] + 8 && mean(&q[t..t + 6]) >= 1.1 {
                roots.push(t)
            }
        }
        roots.push(b);
        for (j, z) in roots.windows(2).enumerate() {
            let (r, stop) = (z[0], z[1]);
            let k = if j == 0 && stop > a + 2 { r.max(a) } else { r };
            if stop > k {
                notes.push((r, weighted(&p, &q, k, stop), mean(&q[k..stop])))
            }
        }
    }
    ensure!(
        notes.len() >= 2,
        "旋律的音高变化太少，无法生成可判定的谱面。"
    );
    let (mut sin, mut cos) = (0f64, 0f64);
    for &(_, key, confidence) in &notes {
        let (s, c) = (key * TAU).sin_cos();
        let weight = confidence * confidence;
        sin += weight * s;
        cos += weight * c;
    }
    let tuning = sin.atan2(cos) / TAU;
    let mut midi: Vec<i32> = notes
        .iter()
        .map(|r| (r.1 - tuning).round_ties_even() as i32)
        .collect();
    for i in 1..notes.len() - 1 {
        let (v, l, r) = (midi[i], midi[i - 1], midi[i + 1]);
        if (v - l).abs() < 10 || (v - r).abs() < 9 || (l - r).abs() > 7 {
            continue;
        }
        let other = if v > l { v - 12 } else { v + 12 };
        if (40..=82).contains(&other) {
            let k = (other - 39) as usize * 5;
            let rows = &scores[notes[i].0..notes[i + 1].0];
            let evidence = rows
                .iter()
                .map(|z| {
                    z[k - 2..k + 3]
                        .iter()
                        .copied()
                        .fold(f32::NEG_INFINITY, f32::max) as f64
                })
                .sum::<f64>()
                / rows.len() as f64;
            if evidence > 0.7f64.max(0.51 * notes[i].2) {
                midi[i] = other
            }
        }
    }
    let mut out: Vec<(usize, i32, f64)> = Vec::new();
    for ((at, _, strength), v) in notes.into_iter().zip(midi) {
        if at >= n - 1 {
            continue;
        }
        if let Some(prev) = out.last() {
            if at < prev.0 + 6 {
                if strength <= prev.2 {
                    continue;
                }
                out.pop();
            }
        }
        out.push((at, v, strength))
    }
    ensure!(
        out.windows(2).any(|r| r[0].1 != r[1].1),
        "旋律过于单一，未找到上升或下降的音符。"
    );
    Ok(out.into_iter().map(|(t, v, _)| (t, v)).collect())
}
