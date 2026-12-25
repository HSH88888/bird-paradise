//! 소리도 파일 없이 계산으로 만든다 (24kHz)
use crate::math::*;
use alloc::vec::Vec;
pub const SR: f32 = 24000.0;
pub struct Snd(pub Vec<f32>);
impl Snd {
    pub fn new() -> Snd { Snd(Vec::new()) }
    fn at(&mut self, i: usize, v: f32) { if self.0.len() <= i { self.0.resize(i + 1, 0.0); } self.0[i] += v; }
    pub fn chirp(mut self, t0: f32, f0: f32, f1: f32, d: f32, v: f32, trill: f32) -> Snd {
        let (n, o) = ((d * SR) as usize, (t0 * SR) as usize); let mut ph = 0.0f32;
        for i in 0..n { let x = i as f32 / n as f32; let u = i as f32 / SR; let f = f0 + (f1 - f0) * sin(PI * x * 0.9) + trill * sin(TAU * 34.0 * u); ph += f / SR; ph -= floor(ph); let e = pow(sin(PI * x), 0.8); self.at(o + i, (sin(TAU * ph) + 0.18 * sin(2.0 * TAU * ph)) * e * v); }
        self
    }
    /// 폭신한 소리 / 날갯짓 / 착지
    pub fn puff(mut self, t0: f32, d: f32, lo: f32, hi: f32, v: f32, seed: u32) -> Snd {
        let (n, o) = ((d * SR) as usize, (t0 * SR) as usize); let mut r = Rng(seed | 1); let (a, b) = (1.0 - exp(-TAU * hi / SR), 1.0 - exp(-TAU * lo / SR)); let (mut p, mut q) = (0.0, 0.0);
        for i in 0..n { let x = i as f32 / n as f32; p += (r.n() - p) * a; q += (p - q) * b; let e = sin(PI * pow(x, 0.6)); self.at(o + i, (p - q) * e * e * v); }
        self
    }
    pub fn thud(mut self, t0: f32, v: f32) -> Snd { let (n, o) = ((0.22 * SR) as usize, (t0 * SR) as usize); let mut ph = 0.0; for i in 0..n { let u = i as f32 / SR; ph += (75.0 + 70.0 * exp(-u * 30.0)) / SR; self.at(o + i, sin(TAU * ph) * exp(-u * 20.0) * v); } self }
    pub fn purr(mut self, d: f32, v: f32) -> Snd { let n = (d * SR) as usize; let mut ph = 0.0; for i in 0..n { let x = i as f32 / n as f32; let u = i as f32 / SR; ph += (560.0 + 70.0 * sin(PI * x)) / SR; let e = sin(PI * x); self.at(i, sin(TAU * ph) * e * (0.55 + 0.45 * sin(TAU * 23.0 * u)) * v); } self }
    /// 맑은 종소리 (배경 음악, 만남, 바람 고리)
    pub fn bell(mut self, t0: f32, f: f32, d: f32, v: f32) -> Snd { let (n, o) = ((d * SR) as usize, (t0 * SR) as usize); let mut p = 0.0f32; let dp = f / SR; for i in 0..n { p += dp; p -= floor(p); let u = i as f32 / SR; let e = exp(-u * 4.2 / d) * (1.0 - exp(-u * 260.0)) * (1.0 - ss(i as f32 / n as f32, 0.85, 1.0)); let q = TAU * p; self.at(o + i, (sin(q) + 0.30 * sin(2.0 * q) * exp(-u * 5.0) + 0.10 * sin(4.0 * q) * exp(-u * 12.0)) * e * v); } self }
}
