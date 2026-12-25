//! 섬 만들기: 높낮이, 침식, 강과 호수, 나무 자리, 땅 색, 그늘을 모두 계산으로 만든다.
//! 한 번에 다 하면 화면이 멈추므로 조금씩 나눠서 진행한다 (step).
use crate::math::*;
use alloc::{vec, vec::Vec};
pub const N: usize = 1025; // 격자 (64칸 덩어리 16개 + 1)
pub const S: f32 = 2300.0; // 가운데에서 끝까지 거리 (m)
pub const CELL: f32 = 2.0 * S / (N as f32 - 1.0);
pub const TC: usize = 32; // 나무 덩어리 (한 변)

fn hs(x: i32, y: i32, s: i32) -> u32 { let mut h = (x as u32).wrapping_mul(374761393).wrapping_add((y as u32).wrapping_mul(668265263)).wrapping_add((s as u32).wrapping_mul(1274126177)); h = (h ^ (h >> 13)).wrapping_mul(1274126177); h ^ (h >> 16) }
pub fn r1(x: i32, y: i32, s: i32) -> f32 { hs(x, y, s) as f32 * (1.0 / 4294967296.0) }
fn fl(x: f32) -> i32 { let i = x as i32; if x < i as f32 { i - 1 } else { i } }
pub fn vn(x: f32, y: f32, s: i32) -> f32 { let (i, j) = (fl(x), fl(y)); let q = |a: f32| a * a * a * (a * (a * 6. - 15.) + 10.); let (a, b) = (q(x - i as f32), q(y - j as f32)); lerp(lerp(r1(i, j, s), r1(i + 1, j, s), a), lerp(r1(i, j + 1, s), r1(i + 1, j + 1, s), a), b) }
pub fn fb(mut x: f32, mut y: f32, o: i32, s: i32) -> f32 { let (mut a, mut r, mut n) = (0.5, 0., 0.); for i in 0..o { r += a * vn(x, y, s + i); n += a; a *= 0.5; let t = x * 1.6 - y * 1.2; y = x * 1.2 + y * 1.6; x = t; } r / n }
fn rg(mut x: f32, mut y: f32, o: i32, s: i32) -> f32 { let (mut a, mut r, mut n, mut w) = (0.5, 0., 0., 1.0f32); for i in 0..o { let mut q = 1. - abs(2. * vn(x, y, s + i) - 1.); q *= q; r += a * q * w; n += a; w = clamp(q * 1.6, 0., 1.); a *= 0.5; let t = x * 1.6 - y * 1.2; y = x * 1.2 + y * 1.6; x = t; } r / n }
fn hy(x: f32, y: f32) -> f32 { sqrt(x * x + y * y) }
fn g2(x: f32, y: f32, cx: f32, cy: f32, r: f32) -> f32 { let (x, y) = (x - cx, y - cy); exp(-(x * x + y * y) / (r * r)) }
fn rgb(r: f32, g: f32, b: f32) -> V3 { let f = |v: f32| pow(v / 255., 2.2); v3(f(r), f(g), f(b)) }
fn mix(a: V3, b: V3, t: f32) -> V3 { a * (1. - t) + b * t }

pub struct Tree { pub p: V3, pub s: f32, pub s0: f32, pub col: V3, pub kind: u8, pub rot: f32 }
struct River { p: Vec<[f32; 3]>, w0: f32, w1: f32 }
impl River {
    fn new(w0: f32, w1: f32, q: &[[f32; 3]]) -> River { let mut o: Vec<[f32; 3]> = q.to_vec(); while o.len() < 9 { let mut t = vec![o[0]]; for w in o.windows(2) { for u in [0.25, 0.75] { t.push([lerp(w[0][0], w[1][0], u), lerp(w[0][1], w[1][1], u), lerp(w[0][2], w[1][2], u)]); } } t.push(o[o.len() - 1]); o = t; } River { p: o, w0, w1 } }
    /// (거리, 수면 높이, 흐름 위치)
    fn at(&self, x: f32, y: f32) -> (f32, f32, f32) { let (mut b, mut lv, mut tt) = (1e9f32, 0., 0.); for i in 0..self.p.len() - 1 { let (a, c) = (self.p[i], self.p[i + 1]); let (dx, dy) = (c[0] - a[0], c[1] - a[1]); let t = clamp(((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy + 1e-9), 0., 1.); let (ex, ey) = (x - a[0] - dx * t, y - a[1] - dy * t); let d = ex * ex + ey * ey; if d < b { b = d; lv = lerp(a[2], c[2], t); tt = (i as f32 + t) / (self.p.len() - 1) as f32; } } (sqrt(b), lv, tt) }
}
/// 계절 비율: 겨울(북서) 가을(북동) 여름(남동) 봄(남서)
pub fn season(x: f32, z: f32) -> [f32; 4] { let (x, y) = (x / S, z / S); let n = fb(x * 14., y * 14., 3, 161) - 0.5; let (nx, ny) = (x + n * 0.16, y + n * 0.12); let w = ss(-nx, -0.03, 0.05) * ss(-ny, -0.03, 0.05); let a = ss(nx, -0.05, 0.03) * ss(-ny, -0.03, 0.05); let u = ss(nx, -0.03, 0.05) * ss(ny, -0.05, 0.03); let p = ss(-nx, -0.05, 0.03) * ss(ny, -0.05, 0.03); let q = w + a + u + p + 1e-4; [w / q, a / q, u / q, p / q] }
/// 땅 높이 (x, y 는 -1..1). k: 0 네 계절 1 구름봉 2 불꽃산 3 초승달
fn height(k: usize, x: f32, y: f32) -> f32 {
    if k > 0 { return height2(k, x, y); }
    let wx = x + 0.20 * (fb(x * 2.2 + 7., y * 2.2, 4, 11) - 0.5); let wy = y + 0.20 * (fb(x * 2.2, y * 2.2 + 9., 4, 21) - 0.5); let cst = fb(x * 3.1 + 3., y * 3.1 + 5., 5, 31) - 0.5;
    let r = hy(wx, wy); let e = 0.88 - r + cst * 0.30; let land = ss(e, 0., 0.1); if e < -0.14 { return -60.; }
    let mut h = -60. + 90. * ss(e, -0.14, 0.04) + land * (16. + 70. * fb(x * 3., y * 3., 6, 121) * ss(e, 0.03, 0.3));
    let win = ss(-wx, -0.08, 0.16) * ss(-wy, -0.08, 0.16); let aut = ss(wx, -0.08, 0.16) * ss(-wy, -0.08, 0.16); let sum = ss(wx, -0.08, 0.16) * ss(wy, -0.08, 0.16); let spr = ss(-wx, -0.08, 0.16) * ss(wy, -0.08, 0.16);
    let rr = rg(x * 2.6 + 9., y * 2.6 + 2., 7, 131); let rv = ss(r, 0.20, 0.38) * ss(e, 0.03, 0.25);
    h += rv * (win * (180. + 660. * rr * (0.45 + g2(wx, wy, -0.42, -0.42, 0.28))) + aut * (60. + 330. * rr) + sum * (20. + 190. * rr * rr) + spr * (24. + 70. * fb(x * 5., y * 5., 5, 141)));
    h = lerp(h, 96., land * (1. - ss(r, 0.17, 0.33))); if r < 0.2 { h = h.min(lerp(62., 100., ss(r, 0.11, 0.19))); } h
}
fn height2(k: usize, x: f32, y: f32) -> f32 {
    let wx = x + 0.20 * (fb(x * 2.2 + 7., y * 2.2, 4, 11) - 0.5); let wy = y + 0.20 * (fb(x * 2.2, y * 2.2 + 9., 4, 21) - 0.5); let cst = fb(x * 3.1 + 3., y * 3.1 + 5., 5, 31) - 0.5; let mut h;
    if k == 1 { let r = hy(wx * 0.95, wy * 1.1); let e = 0.88 - r + cst * 0.34 + 0.10 * g2(x, y, 0.65, 0.25, 0.35) - 0.22 * g2(x, y, 0.10, 0.95, 0.20); if e < -0.14 { return -60.; } let land = ss(e, 0., 0.10); let mt = g2(wx, wy, -0.12, -0.38, 0.40) + 0.55 * g2(wx, wy, 0.38, -0.42, 0.28) + 0.50 * g2(wx, wy, -0.58, -0.12, 0.25); let rr = rg(x * 2.4 + 1., y * 2.4, 7, 41);
        h = -60. + 90. * ss(e, -0.14, 0.04) + land * (18. + 60. * fb(x * 3., y * 3., 6, 51) * ss(e, 0.05, 0.35)) + land * mt * (230. + 560. * rr) + 430. * g2(wx, wy, -0.12, -0.40, 0.13); h + ss(-x, 0.42, 0.75) * ss(e, 0.015, 0.05) * 85. }
    else if k == 2 { let r = hy(wx, wy * 1.06); let e = 0.84 - r + cst * 0.30 + 0.12 * g2(x, y, -0.6, 0.4, 0.3); if e < -0.14 { return -60.; } let q = hy(wx - 0.02, wy + 0.12); let mut cone = 756. * pow(clamp(1. - q / 0.74, 0., 1.), 1.55); let a = atan2(wy + 0.12, wx - 0.02); let rl = rg(a * 3.2 + cos(a) * 2., q * 1.6 + 4., 5, 61); cone *= 0.80 + 0.34 * rl * ss(q, 0.10, 0.3);
        h = -60. + 88. * ss(e, -0.14, 0.04) + ss(e, 0., 0.1) * (16. + 46. * fb(x * 3.5, y * 3.5, 6, 71)) + cone; if q < 0.215 { h = h.min(lerp(300., 450. + 55. * rl, ss(q, 0.115, 0.205))); } h + ss(e, 0., 0.1) * 180. * g2(wx, wy, 0.60, -0.46, 0.17) * (0.5 + rg(x * 4., y * 4., 6, 81)) }
    else if k == 4 { return eden(x, y); }
    else { let r = hy(wx, (wy + 0.02) * 1.03); let a = atan2(wy + 0.02, wx); let d = a - 1.45; let op = abs(d - floor(d / TAU + 0.5) * TAU); let wd = 0.20 * ss(op, 0.45, 1.5) + 0.03; let e = wd - abs(r - 0.66) + cst * 0.20 * ss(op, 0.2, 0.8) - 0.25 * (1. - ss(op, 0.30, 0.62));
        h = -70. + 100. * ss(e, -0.20, 0.03); let lag = 1. - ss(r, 0.40, 0.56); h = h.max(lerp(h, -17. + 26. * (fb(x * 6., y * 6., 5, 91) - 0.45), lag)); h += ss(e, 0., 0.07) * (10. + 30. * fb(x * 4., y * 4., 5, 95)); let mt = ss(e, 0.03, 0.17) * ss(op, 1.0, 2.3); if mt > 0. { h += mt * (150. + 520. * rg(x * 2.9 + 5., y * 2.9, 7, 101)) * (0.55 + 0.45 * ss(op, 1.6, 3.0)); }
        for (ix, iy, ir, ih) in [(0.02f32, 0.10f32, 0.095f32, 95.0f32), (0.24, 0.27, 0.05, 45.), (-0.25, 0.16, 0.055, 60.), (0.02, 0.42, 0.045, 30.), (-0.20, 0.72, 0.10, 55.), (0.30, 0.80, 0.085, 75.), (0.08, 0.93, 0.05, 40.), (-0.48, 0.88, 0.07, 60.), (0.62, 0.86, 0.055, 85.), (0.18, -0.16, 0.04, 35.)] { let d = hy(wx - ix, wy - iy) / ir - cst * 0.9; if d < 1.6 { h = h.max(lerp(-40., ih * (1. - 0.9 * fb(x * 9., y * 9., 4, 111) * d.max(0.)), ss(-d, -1.45, -0.55))); } } h }
}
/// 낙원 섬은 다른 섬보다 작다: 바깥 네모의 1/EK
pub const EK: f32 = 3.4;
/// 낙원 섬 지도는 이만큼 크게 그린다
pub const MK: f32 = 2.6;
/// 호수 물 높이, 호수 가운데, 꽃밭 (가운데 x z, 반지름) 모두 m
pub const LAKE: f32 = 14.; pub const LAKEC: (f32, f32) = (0., 34.); pub const FLOW: (f32, f32, f32) = (345., 90., 190.);
/// 낙원 섬: 가운데 호수, 둘레에 완만한 풀밭과 낮은 바위 언덕, 남쪽에 긴 모래톱
fn eden(x: f32, y: f32) -> f32 {
    let (x, y) = (x * EK, y * EK); let wx = x + 0.18 * (fb(x * 2.2 + 7., y * 2.2, 4, 11) - 0.5); let wy = y + 0.18 * (fb(x * 2.2, y * 2.2 + 9., 4, 21) - 0.5); let r = hy(wx, wy); let e = 0.90 - r + 0.26 * (fb(x * 2.4 + 3., y * 2.4 + 5., 4, 31) - 0.5); if e < -0.62 { return -60.; }
    let beach = 0.05 + 0.09 * ss(wy, 0.2, 0.8); let mut h = lerp(-60., 1.5, ss(e, -0.62, 0.0)) + 2.6 * ss(e, 0., beach * 0.7) + 13. * ss(e, beach * 0.5, beach + 0.16) + ss(e, 0.1, 0.3) * 9. * (fb(x * 4., y * 4., 4, 51) - 0.35);
    let hill = 62. * g2(wx, wy, -0.52, -0.42, 0.20) + 46. * g2(wx, wy, 0.56, -0.38, 0.17) + 26. * g2(wx, wy, -0.62, 0.30, 0.15); h += ss(e, 0.02, 0.2) * hill * (0.45 + 0.9 * rg(x * 3.2 + 2., y * 3.2, 5, 61));
    let bar = abs(hy(x + 0.16, y - 0.42) - 0.78 + 0.22 * (fb(x * 3. + 1., y * 3., 3, 221) - 0.5)) + 0.16 * ss(fb(x * 4.6 + 8., y * 4.6, 3, 231), 0.42, 0.62); if y > 0.55 { h = h.max(lerp(-60., 2.6, ss(-bar, -0.20, -0.03) * ss(y, 0.66, 0.90))); }
    let ld = hy(x - LAKEC.0 / S * EK, (y - LAKEC.1 / S * EK) * 1.18) + 0.10 * (fb(x * 3.5, y * 3.5, 3, 71) - 0.5); lerp(5.5, h, ss(ld, 0.13, 0.37))
}
/// 섬 안의 네 구역 (어디쯤 날고 있는지)
fn zone(k: usize, x: f32, y: f32) -> usize { match k { 1 => if hy(x + 0.12, y + 0.40) < 0.30 { 0 } else if y < 0.10 && x > -0.10 && x < 0.62 { 1 } else if x > 0.0 { 2 } else { 3 }, 2 => if hy(x - 0.02, y + 0.12) < 0.30 { 0 } else if hy(x + 0.57, y - 0.46) < 0.20 { 3 } else if x > 0.26 && y < 0.42 { 1 } else { 2 }, 4 => if hy(x * S - LAKEC.0, y * S - LAKEC.1) < 170. { 1 } else if hy(x * S - FLOW.0, y * S - FLOW.1) < FLOW.2 { 2 } else if hy(x, y) * EK > 0.80 { 3 } else { 0 }, _ => if y < -0.36 { 0 } else if hy(x, y) < 0.46 { 1 } else if y > 0.60 { 3 } else { 2 } } }
pub struct Island { pub k: usize, pub hub: V3, pub h: Vec<f32>, pub w: Vec<f32>, t: Vec<f32>, pub col: Vec<u8>, pub nrm: Vec<u8>, pub trees: Vec<Tree>, pub tix: Vec<u32>, riv: Vec<River>, pool: Vec<[f32; 4]>, stage: usize, row: usize, tmp: Vec<f32>, seed: u32, pub sun: V3 }
const DROPS: usize = 210000;
impl Island {
    pub fn new(k: usize) -> Island {
        let riv = match k { 1 => vec![River::new(0.007, 0.020, &[[-0.02, -0.20, 215.], [0.10, -0.08, 150.], [0.02, 0.06, 96.], [0.17, 0.17, 52.], [0.08, 0.30, 30.], [0.20, 0.44, 14.], [0.10, 0.58, 6.], [0.16, 0.74, 0.], [0.15, 0.92, 0.]]), River::new(0.005, 0.010, &[[0.42, -0.22, 150.], [0.46, -0.02, 80.], [0.34, 0.12, 54.], [0.19, 0.19, 50.]])], 2 => vec![River::new(0.007, 0.016, &[[-0.10, 0.10, 300.], [-0.20, 0.22, 150.], [-0.16, 0.36, 70.], [-0.30, 0.48, 30.], [-0.26, 0.62, 8.], [-0.36, 0.86, 0.]])], 3 => vec![River::new(0.006, 0.014, &[[-0.30, -0.60, 150.], [-0.24, -0.50, 90.], [-0.27, -0.42, 12.], [-0.20, -0.30, 0.]]), River::new(0.005, 0.011, &[[0.52, -0.38, 130.], [0.44, -0.34, 60.], [0.36, -0.28, 0.]])], 4 => vec![River::new(0.0040, 0.0060, &[[-0.03, 0.055, 13.8], [-0.055, 0.10, 11.], [-0.035, 0.15, 7.], [-0.065, 0.20, 3.], [-0.055, 0.25, 0.]])], _ => vec![River::new(0.010, 0.020, &[[-0.12, 0.10, 78.], [-0.26, 0.24, 52.], [-0.22, 0.40, 26.], [-0.42, 0.52, 8.], [-0.60, 0.70, 0.]]), River::new(0.010, 0.020, &[[0.12, 0.10, 78.], [0.28, 0.20, 48.], [0.24, 0.38, 22.], [0.44, 0.50, 6.], [0.60, 0.72, 0.]]), River::new(0.010, 0.018, &[[0.13, -0.09, 78.], [0.32, -0.16, 46.], [0.46, -0.10, 20.], [0.66, -0.18, 4.], [0.96, -0.12, 0.]]), River::new(0.010, 0.018, &[[-0.13, -0.09, 78.], [-0.30, -0.08, 50.], [-0.48, -0.04, 24.], [-0.70, -0.08, 4.], [-0.98, -0.02, 0.]])] };
        let t = &crate::isle::T[k]; Island { k, hub: v3(t.hub.0 * S, 0., t.hub.1 * S), h: vec![0.; N * N], w: vec![0.; N * N], t: vec![0.; N * N], col: vec![0; N * N * 4], nrm: vec![0; N * N * 4], trees: Vec::new(), tix: Vec::new(), riv, pool: Vec::new(), stage: 0, row: 0, tmp: Vec::new(), seed: 9871, sun: v3(-0.62, 0.62, 0.42).nrm() }
    }
    /// 조금씩 진행하고 0..1 진행률을 돌려준다. 1 이면 끝
    pub fn step(&mut self) -> f32 {
        let base = [0.0, 0.30, 0.52, 0.62, 0.66, 0.88, 1.0]; let row = self.row;
        let done = match self.stage {
            0 => { for j in row..(row + 32).min(N) { for i in 0..N { self.h[j * N + i] = height(self.k, 2. * i as f32 / (N - 1) as f32 - 1., 2. * j as f32 / (N - 1) as f32 - 1.); } } self.row += 32; self.row >= N }
            1 => { self.erode(10000); self.row += 1; self.row * 10000 >= DROPS }
            2 => { if row == 0 { self.pools(); } for j in row..(row + 64).min(N) { self.carve(j); } self.row += 64; self.row >= N }
            3 => { if row == 0 { self.spread(); } else { self.plant(); } self.row += 1; self.row > 1 }
            4 => { for j in row..(row + 32).min(N) { self.color(j); } self.row += 32; self.row >= N }
            5 => { if row == 0 { self.tmp = (0..N * N).map(|o| (self.h[o] + self.t[o]).max(self.w[o]).max(0.)).collect(); } for j in row..(row + 32).min(N) { self.shade(j); } self.row += 32; self.row >= N }
            _ => { self.tmp = Vec::new(); self.t = Vec::new(); return 1.0; }
        };
        let tot = [N, DROPS / 10000, N, 2, N, N][self.stage] as f32; let p = lerp(base[self.stage], base[self.stage + 1], (self.row as f32 / tot).min(1.)); if done { self.stage += 1; self.row = 0; } p.min(0.999)
    }
    fn erode(&mut self, cnt: usize) {
        let mut s = self.seed; let mut rn = || { s = s.wrapping_mul(1664525).wrapping_add(1013904223); (s >> 8) as f32 * (1. / 16777216.) }; let hh = &mut self.h;
        for _ in 0..cnt { let mut x = rn() * (N - 5) as f32 + 2.; let mut y = rn() * (N - 5) as f32 + 2.; let (mut dx, mut dy, mut v, mut w, mut sd) = (0.0f32, 0.0f32, 1.0f32, 1.0f32, 0.0f32); if hh[y as usize * N + x as usize] < 2. { continue; }
            for _ in 0..64 { let (i, j) = (x as usize, y as usize); let (a, b) = (x - i as f32, y - j as f32); let o = j * N + i; let p = [hh[o], hh[o + 1], hh[o + N], hh[o + N + 1]]; let gx = ((p[1] - p[0]) * (1. - b) + (p[3] - p[2]) * b) / CELL; let gy = ((p[2] - p[0]) * (1. - a) + (p[3] - p[1]) * a) / CELL; let h0 = (p[0] * (1. - a) + p[1] * a) * (1. - b) + (p[2] * (1. - a) + p[3] * a) * b;
                dx = dx * 0.25 - gx * 0.75; dy = dy * 0.25 - gy * 0.75; let l = sqrt(dx * dx + dy * dy) + 1e-6; dx /= l; dy /= l; let (nx, ny) = (x + dx, y + dy); if nx < 2. || ny < 2. || nx > (N - 4) as f32 || ny > (N - 4) as f32 { break; }
                let (i1, j1) = (nx as usize, ny as usize); let (a1, b1) = (nx - i1 as f32, ny - j1 as f32); let q = j1 * N + i1; let h1 = (hh[q] * (1. - a1) + hh[q + 1] * a1) * (1. - b1) + (hh[q + N] * (1. - a1) + hh[q + N + 1] * a1) * b1; let dh = (h1 - h0) / CELL; let cap = (-dh).max(0.01) * v * w * 10.;
                if sd > cap || dh > 0. { let d = if dh > 0. { sd.min(h1 - h0) } else { (sd - cap) * 0.3 }; sd -= d; hh[o] += d * (1. - a) * (1. - b); hh[o + 1] += d * a * (1. - b); hh[o + N] += d * (1. - a) * b; hh[o + N + 1] += d * a * b; }
                else { let d = ((cap - sd) * 0.28).min(h0 - h1); sd += d; for (k, wt) in [(0i32, 0.28f32), (1, 0.12), (-1, 0.12), (N as i32, 0.12), (-(N as i32), 0.12), (N as i32 + 1, 0.06), (N as i32 - 1, 0.06), (1 - N as i32, 0.06), (-1 - N as i32, 0.06)] { hh[(o as i32 + k) as usize] -= d * wt; } }
                v = sqrt((v * v - dh * 6.).max(0.05)); w *= 0.975; x = nx; y = ny; if h1 < 0. { break; } } }
        self.seed = s;
    }
    /// 침식이 끝난 땅에 맞춰 호수와 온천의 물 높이를 정한다
    fn pools(&mut self) { let p: &[(f32, f32, f32)] = match self.k { 1 => &[(0.30, 0.30, 0.082)], 2 => &[(-0.56, 0.36, 0.040), (-0.60, 0.44, 0.034), (-0.53, 0.46, 0.030), (-0.62, 0.52, 0.030), (-0.55, 0.54, 0.026)], _ => &[] }; self.pool = p.iter().map(|q| [q.0, q.1, q.2, self.ground(q.0 * S, q.1 * S) - 2.]).collect(); if self.k > 0 { self.hub.y = self.ground(self.hub.x, self.hub.z).max(14.); } }
    fn carve(&mut self, j: usize) {
        for i in 0..N { let o = j * N + i; let (x, y) = (2. * i as f32 / (N - 1) as f32 - 1., 2. * j as f32 / (N - 1) as f32 - 1.); let mut h = self.h[o].max(-60.); let mut wl = 0.0f32; let q = hy(x, y);
            if h > -55. { let wob = 0.024 * (vn(x * 22., y * 22., 7) - 0.5) + 0.09 * (vn(x * 8., y * 8., 77) - 0.5) * ss(q, 0.2, 0.35); let wob = if self.k == 4 { wob * 0.22 } else { wob };
                for r in &self.riv { let (d, lv, t) = r.at(x + wob, y - wob * 0.8); let w = lerp(r.w0, r.w1, t); let vs = lerp(0.05, 0.13, ss(lv, 160., 10.)) * if self.k == 0 { 1.7 } else if self.k == 4 { 0.36 } else { 1. }; if d > vs { continue; } let bank = lv + 3. + (d - w).max(0.) * S * 0.10; if lv > 0. { h = lerp(bank.min(h + 2.), h, ss(d, vs * 0.45, vs)); } if d < w { h = h.min(lv - 4. * (1. - d / w * d / w)); if lv > wl { wl = lv; } } else if d < w * 1.6 && lv > 2. && h > 0. { h = h.max(lv + 1.5); } } }
            if self.k == 0 { if q < 0.19 && h < 84. { wl = wl.max(84.); } if q < 0.050 { h = h.max(lerp(97., 70., ss(q, 0.030, 0.050))); } }
            if self.k == 4 && h < LAKE && hy(x * S - LAKEC.0, y * S - LAKEC.1) < 260. { let d = hy(x + 0.045, y - 0.075); if d > 0.028 || h < LAKE - 3. { wl = wl.max(LAKE); } }
            if self.k == 2 { let q = hy(x - 0.02, y + 0.12); if q < 0.2 && h < 322. { wl = 322.; } }
            for p in &self.pool { let d = hy(x - p[0], (y - p[1]) * if self.k == 1 { 1.3 } else { 1. }) + if self.k == 1 { 0.012 } else { 0.005 } * (vn(x * 40., y * 40., 9) - 0.5) * 2.; let o = if self.k == 1 { 2.2 } else { 1.9 }; if d < p[2] * o { h = lerp(p[3] + 2., h, ss(d, p[2] * 1.05, p[2] * o)); } if d < p[2] { h = p[3] - 1. - if self.k == 1 { 10. } else { 2.5 } * (1. - d / p[2]); wl = wl.max(p[3]); } }
            if self.k > 0 { let d = hy(x * S - self.hub.x, y * S - self.hub.z); if d < 75. && wl <= h { h = lerp(self.hub.y, h, ss(d, 26., 75.)); } }
            self.h[o] = h; self.w[o] = wl; }
    }
    /// 물가가 땅속까지 이어지도록 수면을 옆 칸으로 조금 넓힌다
    fn spread(&mut self) { for _ in 0..3 { let p = self.w.clone(); for j in 1..N - 1 { for i in 1..N - 1 { let o = j * N + i; if p[o] <= 0. { let m = p[o - 1].max(p[o + 1]).max(p[o - N]).max(p[o + N]); if m > 0. && self.h[o] > m - 1.5 { self.w[o] = m; } } } } } }
    pub fn ground(&self, x: f32, z: f32) -> f32 { bil(&self.h, x, z) }
    pub fn water(&self, x: f32, z: f32) -> f32 { let (u, v) = (((x / S + 1.) * 0.5 * (N - 1) as f32 + 0.5) as i32, ((z / S + 1.) * 0.5 * (N - 1) as f32 + 0.5) as i32); if u < 0 || v < 0 || u >= N as i32 || v >= N as i32 { return 0.; } self.w[v as usize * N + u as usize].max(0.) }
    fn plant(&mut self) {
        let gap = 13.0; let m = (2. * S / gap) as i32; let mut bins: Vec<Vec<Tree>> = (0..TC * TC).map(|_| Vec::new()).collect();
        for b in 2..m - 2 { for a in 2..m - 2 { let x = -S + (a as f32 + r1(a, b, 1)) * gap; let z = -S + (b as f32 + r1(a, b, 2)) * gap; let h = self.ground(x, z); if h < 7. || self.water(x, z) > h - 0.5 { continue; } let e = 6.; let gx = (self.ground(x + e, z) - self.ground(x - e, z)) / (2. * e); let gz = (self.ground(x, z + e) - self.ground(x, z - e)) / (2. * e); let sl = sqrt(gx * gx + gz * gz); let (u, v) = (x / S, z / S);
            let q = hy(u, v); if self.k == 0 && q < 0.045 || self.k > 0 && hy(x - self.hub.x, z - self.hub.z) < 62. { continue; } let mut p = ss(fb(u * 5. + 2., v * 5., 4, 151), 0.38, 0.47) * (1. - ss(h, 300., 380.)) * (1. - ss(sl, 0.75, 1.15)); if self.k == 0 && q < 0.23 { p *= 0.3; } let d5 = fb(u * 5. + 2., v * 5., 4, 151); let st = 1. - ss(sl, 0.75, 1.15); let mut few = 0.03;
            match self.k { 1 => { p = ss(d5, 0.44, 0.54) * (1. - ss(h, 250., 340.)) * lerp(1., 0.12, ss(v, 0.28, 0.5) * ss(-u, -0.15, 0.1)) * st; } 2 => { p = ss(d5 + 0.25 * ss(v, -0.1, 0.5) - 0.35 * ss(u, 0.15, 0.45), 0.44, 0.54) * (1. - ss(h, 300., 380.)) * st * ss(hy(u + 0.57, v - 0.46), 0.10, 0.15); few = 0.02 * (1. - ss(u, 0.1, 0.25)); } 3 => { p = ss(d5, 0.38, 0.50) * (1. - ss(h, 380., 450.)) * ss(h, 7., 12.) * st; few = 0.05; } 4 => { let fl = ss(hy(x - FLOW.0, z - FLOW.1), FLOW.2 * 0.75, FLOW.2 * 1.05); let sh = ss(hy(x - LAKEC.0, (z - LAKEC.1) * 1.18), 225., 262.); let dd = fb(u * 24. + 2., v * 24., 4, 151); p = (0.55 * ss(dd, 0.44, 0.58) + 0.05) * fl * sh * ss(h, 9., 13.) * (1. - ss(h, 48., 62.)) * st; few = 0.012 * fl * ss(h, 8., 10.) * sh; } _ => {} } p = p.max(few * (1. - ss(sl, 0.4, 0.6))); if r1(a, b, 3) > p { continue; }
            let c = season(x, z); let id = r1(a, b, 5); let mut k = 0; let mut pick = r1(a, b, 6); for i in 0..4 { if pick < c[i] { k = i; break; } pick -= c[i]; }
            let col = match k { 0 => mix(rgb(70., 112., 104.), rgb(96., 140., 124.), id), 1 => if id < 0.33 { rgb(206., 74., 40.) } else if id < 0.66 { rgb(230., 132., 44.) } else { rgb(238., 186., 66.) }, 2 => mix(rgb(52., 118., 48.), rgb(104., 160., 62.), id), _ => if id < 0.55 { rgb(246., 168., 194.) } else { rgb(252., 208., 222.) } };
            let (k, col) = match self.k { 1 => { let c = mix(rgb(56., 112., 52.), rgb(116., 158., 72.), id); if h > 190. + 60. * r1(a, b, 9) { (0, mix(rgb(52., 96., 80.), rgb(80., 124., 100.), id)) } else if v > 0.2 && u < 0.1 && r1(a, b, 9) < 0.3 { (2, mix(rgb(240., 214., 110.), rgb(238., 160., 180.), r1(a, b, 10))) } else { (2, c) } } 2 => { let palm = h < 26. || r1(a, b, 9) < 0.16; (if palm { 0 } else { 2 }, if palm { mix(rgb(70., 140., 60.), rgb(110., 172., 70.), id) } else if r1(a, b, 10) < 0.05 { rgb(226., 84., 50.) } else { mix(rgb(34., 92., 44.), rgb(84., 140., 56.), id) }) } 3 => { let palm = r1(a, b, 9) < 1. - 0.85 * ss(h, 45., 130.); (if palm { 0 } else { 2 }, if palm { mix(rgb(76., 150., 66.), rgb(128., 186., 84.), id) } else if r1(a, b, 10) < 0.08 { rgb(238., 120., 168.) } else { mix(rgb(44., 116., 62.), rgb(98., 160., 74.), id) }) } 4 => { let q = r1(a, b, 9); let blos = fb(u * 14., v * 14., 2, 155); if h > 30. && q < 0.5 { (2, mix(rgb(56., 108., 78.), rgb(84., 134., 90.), id)) } else if blos > 0.56 { (2, if id < 0.6 { rgb(246., 172., 198.) } else { rgb(250., 214., 226.) }) } else if q > 0.9 { (2, rgb(240., 206., 104.)) } else { (2, mix(rgb(66., 132., 58.), rgb(128., 176., 76.), id)) } } _ => (k, col) };
            let s = (1.0 + 0.7 * r1(a, b, 4)) * if k == 2 { 1.15 } else { 1.0 }; let (ci, cj) = (((u + 1.) * 0.5 * TC as f32) as usize, ((v + 1.) * 0.5 * TC as f32) as usize); bins[cj * TC + ci].push(Tree { p: v3(x, h - 0.4, z), s, s0: s, col: col * (0.82 + 0.36 * r1(a, b, 7)), kind: (k == 0) as u8, rot: r1(a, b, 8) * TAU });
            let (gi, gj) = (((u + 1.) * 0.5 * (N - 1) as f32) as usize, ((v + 1.) * 0.5 * (N - 1) as f32) as usize); for (di, dj, f) in [(0, 0, 1.0f32), (1, 0, 0.7), (0, 1, 0.7), (1, 1, 0.5)] { let o = (gj + dj) * N + gi + di; self.t[o] = self.t[o].max(9. * s * f); } } }
        for mut b in bins { b.sort_unstable_by_key(|t| t.kind); self.tix.push(self.trees.len() as u32); self.trees.extend(b); } self.tix.push(self.trees.len() as u32);
    }
    fn color(&mut self, j: usize) {
        for i in 0..N { let o = j * N + i; let (x, y) = (2. * i as f32 / (N - 1) as f32 - 1., 2. * j as f32 / (N - 1) as f32 - 1.); let h = self.h[o]; let (i0, i1, j0, j1) = (i.saturating_sub(1), (i + 1).min(N - 1), j.saturating_sub(1), (j + 1).min(N - 1)); let gx = (self.h[j * N + i1] - self.h[j * N + i0]) / (2. * CELL); let gy = (self.h[j1 * N + i] - self.h[j0 * N + i]) / (2. * CELL); let sl = sqrt(gx * gx + gy * gy);
            let nr = v3(-gx, 1., -gy).nrm(); self.nrm[o * 4] = ((nr.x * 0.5 + 0.5) * 255.) as u8; self.nrm[o * 4 + 1] = ((nr.z * 0.5 + 0.5) * 255.) as u8;
            if h <= -59. { self.col[o * 4..o * 4 + 4].copy_from_slice(&[90, 130, 130, 0]); continue; }
            let n1 = fb(x * 14., y * 14., 5, 161); let n2 = fb(x * 60., y * 60., 3, 171); let c = season(x * S, y * S); let sn = rgb(240., 246., 252.);
            let gr = mix(rgb(226., 234., 242.), sn, n1) * c[0] + mix(rgb(196., 152., 70.), rgb(216., 180., 98.), n1) * c[1] + mix(rgb(88., 148., 58.), rgb(122., 172., 74.), n1) * c[2] + mix(rgb(122., 170., 78.), rgb(160., 192., 104.), n1) * c[3];
            let mut rk = mix(rgb(118., 110., 102.), rgb(166., 156., 142.), n2 * 0.7 + n1 * 0.3); rk = mix(rk, mix(rk, rgb(150., 166., 190.), 0.55), c[0]); let sd = mix(rgb(230., 210., 168.), rgb(244., 228., 194.), n2);
            let (gr, rk, sd) = match self.k { 1 => (mix(rgb(98., 144., 66.), rgb(142., 172., 90.), n1), mix(rgb(112., 104., 96.), rgb(160., 150., 138.), n2 * 0.7 + n1 * 0.3), sd),
                2 => { let lv = ss(x - 0.1 + (n1 - 0.5) * 0.5, 0.12, 0.36) * ss(y + 0.6, 0., 0.3); let g = mix(mix(rgb(84., 134., 54.), rgb(122., 160., 66.), n1), rgb(80., 70., 66.), lv); let g = mix(g, rgb(226., 206., 176.), 1. - ss(hy(x + 0.57, y - 0.46), 0.07, 0.14)); let g = mix(g, mix(rgb(132., 88., 66.), rgb(164., 116., 82.), n1), 1. - ss(hy(x - 0.02, y + 0.12), 0.26, 0.40)); (g, mix(rgb(70., 62., 60.), rgb(112., 96., 88.), n2 * 0.6 + n1 * 0.4), mix(rgb(66., 60., 62.), rgb(92., 86., 86.), n2)) }
                3 => (mix(rgb(96., 154., 68.), rgb(140., 184., 88.), n1), mix(rgb(150., 140., 124.), rgb(196., 184., 162.), n2 * 0.6 + n1 * 0.4), mix(rgb(244., 228., 192.), rgb(252., 242., 216.), n2)),
                4 => { let g = mix(rgb(104., 158., 72.), rgb(146., 188., 92.), n1); let (px, pz) = (x * S, y * S); let f = (1. - ss(hy(px - FLOW.0, pz - FLOW.1) + 90. * (n1 - 0.5), FLOW.2 * 0.80, FLOW.2)).max(0.8 * ss(fb(x * 40., y * 40., 3, 191), 0.60, 0.68)); let q = fb(x * 120. + 4., y * 120., 2, 201); let c = if q < 0.44 { rgb(222., 104., 150.) } else if q < 0.52 { rgb(236., 188., 60.) } else if q < 0.57 { rgb(232., 130., 92.) } else { rgb(136., 100., 204.) }; (mix(g, c, 0.30 * f), mix(rgb(142., 134., 122.), rgb(186., 176., 160.), n2 * 0.6 + n1 * 0.4), mix(rgb(238., 220., 180.), rgb(250., 236., 206.), n2)) }
                _ => (gr, rk, sd) };
            let c = if self.k == 0 { c } else { [0.; 4] };
            let gk = ss(h + (n1 - 0.5) * 5., 5.5, 9.); let rkk = ss(sl + (n2 - 0.5) * 0.35 + (n1 - 0.5) * 0.2, 0.62, 0.92); let mut k = mix(mix(sd, gr, gk), rk, rkk); let snow = c[0] * ss(h, 14., 60.) * (1. - ss(sl + (n2 - 0.5) * 0.5, 1.0, 1.6)); k = mix(k, sn, snow * 0.9); if self.k == 1 { k = mix(k, rk, 0.75 * ss(h + (n1 - 0.5) * 120., 300., 400.)); k = mix(k, sn, ss(h + (n1 - 0.5) * 140., 370., 450.) * (1. - ss(sl + (n2 - 0.5) * 0.5, 1.0, 1.6))); }
            if self.k == 4 && hy(x * S - LAKEC.0, y * S - LAKEC.1) < 270. { k = mix(k, mix(sd, rgb(150., 140., 104.), 0.35), 1. - ss(h + (n1 - 0.5) * 1.6, 14.3, 15.3)); }
            let mut lava = 0.; if self.k == 2 { let lv = ss(x - 0.1 + (n1 - 0.5) * 0.5, 0.2, 0.4) * ss(y + 0.6, 0., 0.3) * ss(h, 10., 25.); if lv > 0. { let cr = abs(fb(x * 9., y * 9., 4, 181) - 0.5); lava = lv * ss(-cr, -0.013, -0.003); k = mix(k, rgb(255., 112., 14.), lava); } } if h < 4. { k = mix(sd, mix(sd, rgb(110., 150., 130.), 0.6), ss(-h, 0., 20.)); }
            if self.w[o] > h { k = mix(k, rgb(120., 130., 100.), 0.5); } let enc = |v: f32| (pow(clamp(v, 0., 1.), 1. / 2.2) * 255.) as u8; let bare = match self.k { 1 => 1. - ss(h, 280., 360.), 2 => (1. - ss(x - 0.1 + (n1 - 0.5) * 0.5, 0.10, 0.26) * ss(y + 0.6, 0., 0.3)) * ss(hy(x + 0.57, y - 0.46), 0.09, 0.15) * ss(hy(x - 0.02, y + 0.12), 0.28, 0.42), _ => 1. - c[0] } * (1. - lava); let reed = if self.k == 4 && h > 13.6 && h < 15.6 && hy(x * S - LAKEC.0, y * S - LAKEC.1) < 270. { ss(fb(x * 26., y * 26., 2, 211), 0.48, 0.54) } else { 0. }; let gk = if self.k == 4 && reed <= 0. && hy(x * S - LAKEC.0, y * S - LAKEC.1) < 270. { ss(h, 14.4, 15.2) } else { gk }; let grass = if reed > 0. { reed } else { 1. } * gk * (1. - rkk) * bare * if reed > 0. { 1. } else { 1. } * (1. - ss(self.w[o] - h, -2.5, -0.5) * ss(self.w[o], 0., 1.)); self.col[o * 4..o * 4 + 4].copy_from_slice(&[enc(k.x), enc(k.y), enc(k.z), (grass * 255.) as u8]); }
    }
    fn shade(&mut self, j: usize) {
        let l = self.sun; let hl = hy(l.x, l.z); let (dx, dz, rise) = (l.x / hl, l.z / hl, l.y / hl * CELL); let tp = &self.tmp;
        for i in 0..N { let o = j * N + i; let h0 = tp[o]; let mut s = 1.0f32; let mut ao = 0.0f32; if self.h[o] > -20. { let gh = self.h[o].max(self.w[o]); let (mut h, mut x, mut y) = (gh + 1.5, i as f32, j as f32); for q in 1..270 { x += dx; y += dz; h += rise; if x < 1. || y < 1. || x > (N - 2) as f32 || y > (N - 2) as f32 || h > 1010. { break; } let d = h - tp[y as usize * N + x as usize]; s = s.min(d / (2.5 + q as f32 * 0.2) * 0.5 + 0.5); if s <= 0. { break; } }
                for q in 0..12 { let a = q as f32 * 2.4; let r = 1. + q as f32 * 1.2; let u = clamp(i as f32 + cos(a) * r, 0., (N - 1) as f32) as usize; let v = clamp(j as f32 + sin(a) * r, 0., (N - 1) as f32) as usize; ao += clamp((tp[v * N + u] - gh) / (r * CELL), -0.2, 1.4); } } let _ = h0;
            self.nrm[o * 4 + 2] = (exp(-1.5 * (ao / 12.).max(0.)) * 255.) as u8; self.nrm[o * 4 + 3] = (clamp(s, 0., 1.) * 255.) as u8; }
    }
    /// 작은 지도 (256x256)
    pub fn map(&self) -> Vec<u8> { let m = 256; let mut o = vec![255u8; m * m * 4]; for j in 0..m { for i in 0..m { let g = |i: usize| if self.k == 4 { (512. + (i as f32 - 127.5) * 4. / MK) as usize } else { i * 4 + 2 }; let q = g(j) * N + g(i); let h = self.h[q]; let c = if self.w[q] > h && self.w[q] > 0. { [92, 178, 206] } else if h < 0. { let t = ss(h, -40., -1.); [lerp(38., 96., t) as u8, lerp(98., 190., t) as u8, lerp(150., 204., t) as u8] } else { let s = 0.62 + 0.38 * self.nrm[q * 4 + 3] as f32 / 255.; [(self.col[q * 4] as f32 * s) as u8, (self.col[q * 4 + 1] as f32 * s) as u8, (self.col[q * 4 + 2] as f32 * s) as u8] }; o[(j * m + i) * 4..(j * m + i) * 4 + 3].copy_from_slice(&c); } } o }
    /// 강을 따라 바람 고리를 놓을 자리
    pub fn river_points(&self) -> Vec<(V3, V3)> { let mut o = Vec::new(); for r in &self.riv { let n = 5; for k in 0..n { let t = (k as f32 + 0.8) / (n as f32 + 0.4) * (r.p.len() - 1) as f32; let i = t as usize; let (a, b) = (r.p[i], r.p[i + 1]); let f = t - i as f32; let (x, z) = (lerp(a[0], b[0], f) * S, lerp(a[1], b[1], f) * S); let d = v3((b[0] - a[0]) * S, b[2] - a[2], (b[1] - a[1]) * S).nrm(); o.push((v3(x, 0., z), d)); } }
        let p = |x: f32, z: f32, a: f32| (v3(x * S, 0., z * S), v3(sin(a), 0., cos(a))); match self.k { 1 => { for i in 0..6 { let a = -0.4 + i as f32 * 0.42; o.push(p(-0.72 + 0.05 * sin(i as f32), -0.02 + 0.10 * i as f32, 0.15)); let _ = a; } } 2 => { for i in 0..8 { let a = i as f32 * TAU / 8.; o.push(p(0.02 + sin(a) * 0.13, -0.12 + cos(a) * 0.13, a + PI * 0.5)); } for i in 0..5 { o.push(p(0.50 + 0.05 * sin(i as f32 * 1.4), -0.20 + 0.11 * i as f32, 0.)); } } 3 => { for i in 0..12 { let a = i as f32 * TAU / 12.; o.push(p(0.02 + sin(a) * 0.26, 0.10 + cos(a) * 0.26, a + PI * 0.5)); } } _ => {} } o }
    pub fn region(&self, x: f32, z: f32) -> (usize, f32) { if self.k == 0 { let c = season(x, z); let mut k = 0; for i in 1..4 { if c[i] > c[k] { k = i; } } (k, c[k]) } else { (zone(self.k, x / S, z / S), 1.) } }
    /// 등대 자리: 바라는 곳에서 가장 가까운 단단한 땅
    pub fn light(&self) -> Option<V3> { let (x, z) = crate::isle::T[self.k].light?; let mut b = (1e9f32, None); for i in 0..1600 { let q = sqrt(i as f32) * 9.; let a = i as f32 * 2.39996; let p = v3(x * S + q * cos(a), 0., z * S + q * sin(a)); let h = self.ground(p.x, p.z); let sl = abs(self.ground(p.x + 6., p.z) - h) + abs(self.ground(p.x, p.z + 6.) - h); if h > 12. && sl < 4. && q < b.0 { b = (q, Some(v3(p.x, h, p.z))); } } b.1 }
}
fn bil(a: &[f32], x: f32, z: f32) -> f32 { let (u, v) = ((x / S + 1.) * 0.5 * (N - 1) as f32, (z / S + 1.) * 0.5 * (N - 1) as f32); if u < 0. || v < 0. || u >= (N - 1) as f32 || v >= (N - 1) as f32 { return -60.; } let (i, j) = (u as usize, v as usize); let (f, g) = (u - i as f32, v - j as f32); let o = j * N + i; (a[o] * (1. - f) + a[o + 1] * f) * (1. - g) + (a[o + N] * (1. - f) + a[o + N + 1] * f) * g }
