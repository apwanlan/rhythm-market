use super::*;
use rustfft::{num_complex::Complex32, Fft, FftPlanner};
use std::sync::Arc;

struct Spectrum {
    plan: Arc<dyn Fft<f32>>,
    input: Vec<Complex32>,
    scratch: Vec<Complex32>,
    window: Vec<f32>,
}
impl Spectrum {
    fn new(size: usize, width: usize) -> Self {
        let plan = FftPlanner::new().plan_fft_forward(size);
        let scratch = vec![Complex32::default(); plan.get_inplace_scratch_len()];
        let window = (0..width)
            .map(|i| (0.5 - 0.5 * (TAU * i as f64 / (width - 1) as f64).cos()) as f32)
            .collect();
        Self {
            plan,
            scratch,
            window,
            input: vec![Complex32::default(); size],
        }
    }
    fn sample(&mut self, x: &[f32], at: usize, out: &mut [f32]) {
        self.input.fill(Complex32::default());
        let half = self.window.len() / 2;
        let left = half.saturating_sub(at);
        let start = at.saturating_sub(half);
        let n = (x.len() - start).min(self.window.len() - left);
        for i in 0..n {
            self.input[left + i].re = x[start + i] * self.window[left + i]
        }
        self.plan
            .process_with_scratch(&mut self.input, &mut self.scratch);
        for (o, v) in out.iter_mut().zip(&self.input) {
            *o = v.norm()
        }
    }
}
pub(super) fn onsets(mid: &[f32]) -> Vec<f64> {
    let mut spec = Spectrum::new(1024, 1024);
    let mut last = [0f32; 513];
    let mut frame = [0f32; 513];
    let mut result = Vec::with_capacity(mid.len() / 80);
    for at in (0..=mid.len()).step_by(80) {
        spec.sample(mid, at, &mut frame);
        let mut sum = 0.0;
        for (a, b) in frame.iter().zip(&mut last) {
            let v = (*a * 20.0).ln_1p();
            sum += (v - *b).max(0.) as f64;
            *b = v;
        }
        if at > 0 {
            result.push((sum / 513.) as f32 as f64)
        }
    }
    result
}

fn interp(x: f64, xs: &[f64], ys: &[f64]) -> f64 {
    for j in 1..xs.len() {
        if x < xs[j] {
            return ys[j - 1] + (x - xs[j - 1]) * (ys[j] - ys[j - 1]) / (xs[j] - xs[j - 1]);
        }
    }
    *ys.last().unwrap()
}
#[derive(Default, Clone, Copy)]
struct Partial {
    idx: usize,
    lo: usize,
    hi: usize,
    w: f32,
}
struct Filter {
    partials: [Partial; 17],
    bias: [f64; 2],
}
fn filter_bank() -> Vec<Filter> {
    let bin = |a: f64| (a * 4096.0 / RATE as f64).round_ties_even().min(2048.) as usize;
    (0..N)
        .map(|i| {
            let key = pitch(i);
            let f0 = 440.0 * 2.0f64.powf((key - 69.) / 12.);
            let mut parts = [Partial::default(); 17];
            let mut weights = [0.; 17];
            for (n, p) in parts.iter_mut().enumerate() {
                let h = (n + 1) as f64;
                let hz = f0 * h;
                let delta = bin((0.30 * f0).min(16. + 0.022 * hz).max(25.));
                p.idx = bin(hz);
                p.lo = p.idx.saturating_sub(delta);
                p.hi = (p.idx + delta).min(2048);
                weights[n] = h.powf(-0.40)
                    * interp(
                        hz,
                        &[0., 95., 200., 360., 850., 3000., 5200., 6200., 8500.],
                        &[0.05, 0.16, 0.67, 1., 1., 0.94, 0.55, 0., 0.],
                    );
            }
            let norm = weights.iter().map(|x| x * x).sum::<f64>().powf(0.42);
            for (p, w) in parts.iter_mut().zip(weights) {
                p.w = (w / norm) as f32
            }
            Filter {
                partials: parts,
                bias: [
                    interp(
                        key,
                        &[39., 44., 49., 55., 67., 74., 80., 83.],
                        &[0.50, 0.74, 0.95, 1.05, 1.04, 0.94, 0.82, 0.72],
                    ),
                    interp(key, &[39., 48., 66., 75., 83.], &[0.84, 1., 1., 0.94, 0.81]),
                ],
            }
        })
        .collect()
}
fn salience(mag: &[f64], bank: &[Filter], which: usize) -> (Scores, f64) {
    let mut white = uniform(mag, 161);
    for (w, &m) in white.iter_mut().zip(mag) {
        *w = (m as f32 / (0.8 + *w as f32).powf(0.39)) as f64
    }
    let mut row = [0f32; N];
    let mut maximum = f32::NEG_INFINITY;
    for (i, f) in bank.iter().enumerate() {
        let mut bands = [0f32; 2];
        for (j, p) in f.partials.iter().enumerate() {
            bands[j % 2] +=
                (white[p.idx] as f32 - 0.48 * (white[p.lo] as f32 + white[p.hi] as f32)) * p.w;
        }
        let [odd, even] = bands;
        row[i] = ((odd + even - 0.63 * (even - 1.5 * odd).max(0.)) as f64 * f.bias[which]) as f32;
        maximum = maximum.max(row[i]);
    }
    let mut ordered = row;
    let median = *ordered.select_nth_unstable_by(N / 2, f32::total_cmp).1;
    let avg = row.iter().map(|&v| v as f64).sum::<f64>() / N as f64;
    let den = (row.iter().map(|&v| (v as f64 - avg).powi(2)).sum::<f64>() / N as f64)
        .sqrt()
        .max(0.65) as f32;
    for v in &mut row {
        *v = (*v - median) / den
    }
    (row, maximum as f64)
}
/// Extract the center-enhanced and full-mix hypotheses. Only two previous band
/// vectors are needed for spectral flux, even on a 12-minute song.
pub(super) fn spectra(
    mid: &[f32],
    side: &[f32],
    progress: &impl Fn(usize),
) -> (Vec<Scores>, Vec<f64>, Vec<f64>) {
    let n = mid.len() / 160 + 1;
    let bank = filter_bank();
    let mut spectrum = Spectrum::new(4096, 1280);
    let mut a = [0f32; 2049];
    let mut b = a;
    let mut weighted = vec![0.; 2049];
    let mut mix = weighted.clone();
    let mut history = [[0f32; 189]; 2];
    let mut flux = vec![0.; n];
    let mut rows = Vec::with_capacity(n);
    let mut voices = Vec::with_capacity(n);
    let stereo = side.iter().any(|&v| v != 0.);
    for k in 0..n {
        if k % n.div_ceil(75) == 0 {
            progress(8 + k * 75 / n);
        }
        spectrum.sample(mid, k * 160, &mut a);
        if stereo {
            spectrum.sample(side, k * 160, &mut b)
        }
        let mut bands = [0f32; 189];
        for j in 0..a.len() {
            let v = a[j];
            let center = v / (v + 1.7 * b[j] + 0.025);
            weighted[j] = (v.powf(0.65) * (0.17 + 0.83 * center.powf(1.55))) as f64;
            mix[j] = v.powf(0.70) as f64;
            if (24..1536).contains(&j) {
                bands[(j - 24) / 8] += v * (0.23 + 0.77 * center);
            }
        }
        let mut diff = 0f64;
        for (&v, old) in bands.iter().zip(&mut history[k % 2]) {
            let next = (v * 0.7).ln_1p();
            diff += (next - *old).max(0.) as f64;
            *old = next;
        }
        if k >= 2 {
            flux[k - 1] = diff / 189.0
        }
        let (voice, confidence) = salience(&weighted, &bank, 0);
        voices.push(confidence);
        rows.push((voice, salience(&mix, &bank, 1).0));
    }
    let valid = smooth(
        &voices
            .iter()
            .map(|v| ((v - 1.9) / 2.15).clamp(0., 1.))
            .collect::<Vec<_>>(),
        2.2,
    );
    let mut combined = Vec::with_capacity(n);
    for ((a, b), c) in rows.into_iter().zip(valid) {
        let weight = 0.32 + 0.56 * c as f32;
        combined.push(std::array::from_fn::<_, N, _>(|i| {
            a[i] * weight + b[i] * (1. - weight)
        }));
    }
    let w = kernel(1.2);
    let scores = (0..n)
        .map(|i| {
            let mut out = [0f64; N];
            for (j, &v) in w.iter().enumerate() {
                let k = reflect((i + j) as isize - (w.len() / 2) as isize, n);
                for (sum, &s) in out.iter_mut().zip(&combined[k]) {
                    *sum += s as f64 * v
                }
            }
            out.map(|a| a as f32)
        })
        .collect();
    (scores, voices, flux)
}
