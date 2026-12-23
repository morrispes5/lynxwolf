//! The numbers behind `examples/loudness.rs`, shared with `tests/loudness.rs` so that both
//! measure the same way.

use std::f32::consts::{FRAC_1_SQRT_2, PI};

use lynxwolf::audio::synth::SAMPLE_RATE;

/// What was measured on one sound. See the top of `examples/loudness.rs`.
#[derive(Debug, Clone, Copy)]
pub struct Numbers {
    pub peak: f32,
    pub loud: f32,
    pub phone: f32,
    pub dc: f32,
    pub jump: f32,
    pub seam: f32,
    pub low: f32,
}

/// Measures a cue (`cue` true: its loudest window) or a looping song.
pub fn measure(s: &[f32], cue: bool) -> Numbers {
    let power = |s: &[f32]| s.iter().map(|x| x * x).sum::<f32>();
    let weighted = k_weighted(s);
    let phone = k_weighted(&biquad(s, high_pass(300.0, FRAC_1_SQRT_2)));
    let low_pass = |s: &[f32], q| biquad(s, low_pass(150.0, q));
    // Fourth-order Butterworth.
    let low = low_pass(&low_pass(s, 0.5412), 1.3066);
    let (first, last) = (
        s.first().copied().unwrap_or(0.0),
        s.last().copied().unwrap_or(0.0),
    );
    Numbers {
        peak: s.iter().fold(0.0, |m, x| m.max(x.abs())),
        loud: loudness(&weighted, cue),
        phone: loudness(&phone, cue),
        dc: s.iter().sum::<f32>() / s.len().max(1) as f32,
        jump: s.windows(2).fold(0.0, |m, w| m.max((w[1] - w[0]).abs())),
        seam: (first - last).abs(),
        low: power(&low) / power(s).max(f32::EPSILON),
    }
}

/// Decibels of an amplitude gain.
pub fn db(gain: f32) -> f32 {
    20.0 * gain.log10()
}

fn loudness(weighted: &[f32], cue: bool) -> f32 {
    let window = (SAMPLE_RATE as usize * 2) / 5;
    let hop = window / 4;
    let mut padded = weighted.to_vec();
    padded.resize(padded.len().max(window), 0.0);
    let windows: Vec<f32> = (0..=(padded.len() - window) / hop)
        .map(|i| {
            let w = &padded[i * hop..i * hop + window];
            w.iter().map(|x| x * x).sum::<f32>() / window as f32
        })
        .collect();
    let mean = |w: &[f32]| w.iter().sum::<f32>() / w.len().max(1) as f32;
    let power = if cue {
        windows.iter().fold(0.0, |m: f32, p| m.max(*p))
    } else {
        let gate = mean(&windows) * 0.1;
        let heard: Vec<f32> = windows.iter().copied().filter(|p| *p > gate).collect();
        mean(&heard)
    };
    -0.691 + 10.0 * power.max(1e-12).log10()
}

/// Feed-forward and feed-back coefficients of a second-order filter (a0 is 1).
type Biquad = ([f32; 3], [f32; 2]);

fn biquad(s: &[f32], (b, a): Biquad) -> Vec<f32> {
    let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
    s.iter()
        .map(|&x| {
            let y = b[0] * x + b[1] * x1 + b[2] * x2 - a[0] * y1 - a[1] * y2;
            (x2, x1, y2, y1) = (x1, x, y1, y);
            y
        })
        .collect()
}

/// The two K-weighting filters of BS.1770, designed for this sample rate as libebur128 does.
fn k_weighted(s: &[f32]) -> Vec<f32> {
    let rate = SAMPLE_RATE as f32;
    let (k, q) = ((PI * 1681.974 / rate).tan(), 0.707_175);
    let high = 10f32.powf(3.999_844 / 20.0);
    let band = high.powf(0.499_666_77);
    let a0 = 1.0 + k / q + k * k;
    let shelf = (
        [
            (high + band * k / q + k * k) / a0,
            2.0 * (k * k - high) / a0,
            (high - band * k / q + k * k) / a0,
        ],
        [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
    );
    let (k, q) = ((PI * 38.135_47 / rate).tan(), 0.500_327);
    let a0 = 1.0 + k / q + k * k;
    let rumble = (
        [1.0, -2.0, 1.0],
        [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
    );
    biquad(&biquad(s, shelf), rumble)
}

fn design(hz: f32, q: f32) -> (f32, f32, [f32; 2]) {
    let w = 2.0 * PI * hz / SAMPLE_RATE as f32;
    let alpha = w.sin() / (2.0 * q);
    let a0 = 1.0 + alpha;
    (w.cos(), a0, [-2.0 * w.cos() / a0, (1.0 - alpha) / a0])
}

fn low_pass(hz: f32, q: f32) -> Biquad {
    let (cos, a0, a) = design(hz, q);
    let b = (1.0 - cos) / 2.0 / a0;
    ([b, 2.0 * b, b], a)
}

fn high_pass(hz: f32, q: f32) -> Biquad {
    let (cos, a0, a) = design(hz, q);
    let b = (1.0 + cos) / 2.0 / a0;
    ([b, -2.0 * b, b], a)
}
