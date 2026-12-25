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

pub struct Tree { pub p: V3, pub s: f32, pub col: V3, pub kind: u8, pub rot: f32 }
struct River { p: Vec<[f32; 3]>, w0: f32, w1: f32 }
impl River {
    fn new(w0: f32, w1: f32, q: &[[f32; 3]]) -> River { let mut o: Vec<[f32; 3]> = q.to_vec(); while o.len() < 9 { let mut t = vec![o[0]]; for w in o.windows(2) { for u in [0.25, 0.75] { t.push([lerp(w[0][0], w[1][0], u), lerp(w[0][1], w[1][1], u), lerp(w[0][2], w[1][2], u)]); } } t.push(o[o.len() - 1]); o = t; } River { p: o, w0, w1 } }
    /// (거리, 수면 높이, 흐름 위치)
    fn at(&self, x: f32, y: f32) -> (f32, f32, f32) { let (mut b, mut lv, mut tt) = (1e9f32, 0., 0.); for i in 0..self.p.len() - 1 { let (a, c) = (self.p[i], self.p[i + 1]); let (dx, dy) = (c[0] - a[0], c[1] - a[1]); let t = clamp(((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy + 1e-9), 0., 1.); let (ex, ey) = (x - a[0] - dx * t, y - a[1] - dy * t); let d = ex * ex + ey * ey; if d < b { b = d; lv = lerp(a[2], c[2], t); tt = (i as f32 + t) / (self.p.len() - 1) as f32; } } (sqrt(b), lv, tt) }
}
/// 계절 비율: 겨울(북서) 가을(북동) 여름(남동) 봄(남서)
pub fn season(x: f32, z: f32) -> [f32; 4] { let (x, y) = (x / S, z / S); let n = fb(x * 14., y * 14., 3, 161) - 0.5; let (nx, ny) = (x + n * 0.16, y + n * 0.12); let w = ss(-nx, -0.03, 0.05) * ss(-ny, -0.03, 0.05); let a = ss(nx, -0.05, 0.03) * ss(-ny, -0.03, 0.05); let u = ss(nx, -0.03, 0.05) * ss(ny, -0.05, 0.03); let p = ss(-nx, -0.05, 0.03) * ss(ny, -0.05, 0.03); let q = w + a + u + p + 1e-4; [w / q, a / q, u / q, p / q] }
/// 네 계절 섬의 땅 높이 (x, y 는 -1..1)
fn height(x: f32, y: f32) -> f32 {
    let wx = x + 0.20 * (fb(x * 2.2 + 7., y * 2.2, 4, 11) - 0.5); let wy = y + 0.20 * (fb(x * 2.2, y * 2.2 + 9., 4, 21) - 0.5); let cst = fb(x * 3.1 + 3., y * 3.1 + 5., 5, 31) - 0.5;
    let r = hy(wx, wy); let e = 0.88 - r + cst * 0.30; let land = ss(e, 0., 0.1); if e < -0.14 { return -60.; }
    let mut h = -60. + 90. * ss(e, -0.14, 0.04) + land * (16. + 70. * fb(x * 3., y * 3., 6, 121) * ss(e, 0.03, 0.3));
    let win = ss(-wx, -0.08, 0.16) * ss(-wy, -0.08, 0.16); let aut = ss(wx, -0.08, 0.16) * ss(-wy, -0.08, 0.16); let sum = ss(wx, -0.08, 0.16) * ss(wy, -0.08, 0.16); let spr = ss(-wx, -0.08, 0.16) * ss(wy, -0.08, 0.16);
    let rr = rg(x * 2.6 + 9., y * 2.6 + 2., 7, 131); let rv = ss(r, 0.20, 0.38) * ss(e, 0.03, 0.25);
    h += rv * (win * (180. + 660. * rr * (0.45 + g2(wx, wy, -0.42, -0.42, 0.28))) + aut * (60. + 330. * rr) + sum * (20. + 190. * rr * rr) + spr * (24. + 70. * fb(x * 5., y * 5., 5, 141)));
    h = lerp(h, 96., land * (1. - ss(r, 0.17, 0.33))); if r < 0.2 { h = h.min(lerp(62., 100., ss(r, 0.11, 0.19))); } h
}
pub struct Island { pub h: Vec<f32>, pub w: Vec<f32>, t: Vec<f32>, pub col: Vec<u8>, pub nrm: Vec<u8>, pub trees: Vec<Tree>, pub tix: Vec<u32>, riv: Vec<River>, stage: usize, row: usize, tmp: Vec<f32>, seed: u32, pub sun: V3 }
const DROPS: usize = 210000;
impl Island {
    pub fn new() -> Island {
        let riv = vec![River::new(0.010, 0.020, &[[-0.12, 0.10, 78.], [-0.26, 0.24, 52.], [-0.22, 0.40, 26.], [-0.42, 0.52, 8.], [-0.60, 0.70, 0.]]), River::new(0.010, 0.020, &[[0.12, 0.10, 78.], [0.28, 0.20, 48.], [0.24, 0.38, 22.], [0.44, 0.50, 6.], [0.60, 0.72, 0.]]), River::new(0.010, 0.018, &[[0.13, -0.09, 78.], [0.32, -0.16, 46.], [0.46, -0.10, 20.], [0.66, -0.18, 4.], [0.96, -0.12, 0.]]), River::new(0.010, 0.018, &[[-0.13, -0.09, 78.], [-0.30, -0.08, 50.], [-0.48, -0.04, 24.], [-0.70, -0.08, 4.], [-0.98, -0.02, 0.]])];
        Island { h: vec![0.; N * N], w: vec![0.; N * N], t: vec![0.; N * N], col: vec![0; N * N * 4], nrm: vec![0; N * N * 4], trees: Vec::new(), tix: Vec::new(), riv, stage: 0, row: 0, tmp: Vec::new(), seed: 9871, sun: v3(-0.62, 0.62, 0.42).nrm() }
    }
    /// 조금씩 진행하고 0..1 진행률을 돌려준다. 1 이면 끝
    pub fn step(&mut self) -> f32 {
        let base = [0.0, 0.30, 0.52, 0.62, 0.66, 0.88, 1.0]; let row = self.row;
        let done = match self.stage {
            0 => { for j in row..(row + 32).min(N) { for i in 0..N { self.h[j * N + i] = height(2. * i as f32 / (N - 1) as f32 - 1., 2. * j as f32 / (N - 1) as f32 - 1.); } } self.row += 32; self.row >= N }
            1 => { self.erode(10000); self.row += 1; self.row * 10000 >= DROPS }
            2 => { for j in row..(row + 64).min(N) { self.carve(j); } self.row += 64; self.row >= N }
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
    fn carve(&mut self, j: usize) {
        for i in 0..N { let o = j * N + i; let (x, y) = (2. * i as f32 / (N - 1) as f32 - 1., 2. * j as f32 / (N - 1) as f32 - 1.); let mut h = self.h[o].max(-60.); let mut wl = 0.0f32; let q = hy(x, y);
            if h > -55. { let wob = 0.024 * (vn(x * 22., y * 22., 7) - 0.5) + 0.09 * (vn(x * 8., y * 8., 77) - 0.5) * ss(q, 0.2, 0.35);
                for r in &self.riv { let (d, lv, t) = r.at(x + wob, y - wob * 0.8); let w = lerp(r.w0, r.w1, t); let vs = lerp(0.05, 0.13, ss(lv, 160., 10.)) * 1.7; if d > vs { continue; } let bank = lv + 3. + (d - w).max(0.) * S * 0.10; if lv > 0. { h = lerp(bank.min(h + 2.), h, ss(d, vs * 0.45, vs)); } if d < w { h = h.min(lv - 4. * (1. - d / w * d / w)); if lv > wl { wl = lv; } } else if d < w * 1.6 && lv > 2. && h > 0. { h = h.max(lv + 1.5); } } }
            if q < 0.19 && h < 84. { wl = wl.max(84.); } if q < 0.050 { h = h.max(lerp(97., 70., ss(q, 0.030, 0.050))); }
            self.h[o] = h; self.w[o] = wl; }
    }
    /// 물가가 땅속까지 이어지도록 수면을 옆 칸으로 조금 넓힌다
    fn spread(&mut self) { for _ in 0..3 { let p = self.w.clone(); for j in 1..N - 1 { for i in 1..N - 1 { let o = j * N + i; if p[o] <= 0. { let m = p[o - 1].max(p[o + 1]).max(p[o - N]).max(p[o + N]); if m > 0. && self.h[o] > m - 1.5 { self.w[o] = m; } } } } } }
    pub fn ground(&self, x: f32, z: f32) -> f32 { bil(&self.h, x, z) }
    pub fn water(&self, x: f32, z: f32) -> f32 { let (u, v) = (((x / S + 1.) * 0.5 * (N - 1) as f32 + 0.5) as i32, ((z / S + 1.) * 0.5 * (N - 1) as f32 + 0.5) as i32); if u < 0 || v < 0 || u >= N as i32 || v >= N as i32 { return 0.; } self.w[v as usize * N + u as usize].max(0.) }
    fn plant(&mut self) {
        let gap = 13.0; let m = (2. * S / gap) as i32; let mut bins: Vec<Vec<Tree>> = (0..TC * TC).map(|_| Vec::new()).collect();
        for b in 2..m - 2 { for a in 2..m - 2 { let x = -S + (a as f32 + r1(a, b, 1)) * gap; let z = -S + (b as f32 + r1(a, b, 2)) * gap; let h = self.ground(x, z); if h < 7. || self.water(x, z) > h - 0.5 { continue; } let e = 6.; let gx = (self.ground(x + e, z) - self.ground(x - e, z)) / (2. * e); let gz = (self.ground(x, z + e) - self.ground(x, z - e)) / (2. * e); let sl = sqrt(gx * gx + gz * gz); let (u, v) = (x / S, z / S);
            let q = hy(u, v); if q < 0.045 { continue; } let mut p = ss(fb(u * 5. + 2., v * 5., 4, 151), 0.38, 0.47) * (1. - ss(h, 300., 380.)) * (1. - ss(sl, 0.75, 1.15)); if q < 0.23 { p *= 0.3; } p = p.max(0.03 * (1. - ss(sl, 0.4, 0.6))); if r1(a, b, 3) > p { continue; }
            let c = season(x, z); let id = r1(a, b, 5); let mut k = 0; let mut pick = r1(a, b, 6); for i in 0..4 { if pick < c[i] { k = i; break; } pick -= c[i]; }
            let col = match k { 0 => mix(rgb(70., 112., 104.), rgb(96., 140., 124.), id), 1 => if id < 0.33 { rgb(206., 74., 40.) } else if id < 0.66 { rgb(230., 132., 44.) } else { rgb(238., 186., 66.) }, 2 => mix(rgb(52., 118., 48.), rgb(104., 160., 62.), id), _ => if id < 0.55 { rgb(246., 168., 194.) } else { rgb(252., 208., 222.) } };
            let s = (1.0 + 0.7 * r1(a, b, 4)) * if k == 2 { 1.15 } else { 1.0 }; let (ci, cj) = (((u + 1.) * 0.5 * TC as f32) as usize, ((v + 1.) * 0.5 * TC as f32) as usize); bins[cj * TC + ci].push(Tree { p: v3(x, h - 0.4, z), s, col: col * (0.82 + 0.36 * r1(a, b, 7)), kind: (k == 0) as u8, rot: r1(a, b, 8) * TAU });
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
            let gk = ss(h + (n1 - 0.5) * 5., 5.5, 9.); let rkk = ss(sl + (n2 - 0.5) * 0.35 + (n1 - 0.5) * 0.2, 0.62, 0.92); let mut k = mix(mix(sd, gr, gk), rk, rkk); let snow = c[0] * ss(h, 14., 60.) * (1. - ss(sl + (n2 - 0.5) * 0.5, 1.0, 1.6)); k = mix(k, sn, snow * 0.9); if h < 4. { k = mix(sd, mix(sd, rgb(110., 150., 130.), 0.6), ss(-h, 0., 20.)); }
            if self.w[o] > h { k = mix(k, rgb(120., 130., 100.), 0.5); } let enc = |v: f32| (pow(clamp(v, 0., 1.), 1. / 2.2) * 255.) as u8; let grass = gk * (1. - rkk) * (1. - c[0]) * (1. - ss(self.w[o] - h, -2.5, -0.5) * ss(self.w[o], 0., 1.)); self.col[o * 4..o * 4 + 4].copy_from_slice(&[enc(k.x), enc(k.y), enc(k.z), (grass * 255.) as u8]); }
    }
    fn shade(&mut self, j: usize) {
        let l = self.sun; let hl = hy(l.x, l.z); let (dx, dz, rise) = (l.x / hl, l.z / hl, l.y / hl * CELL); let tp = &self.tmp;
        for i in 0..N { let o = j * N + i; let h0 = tp[o]; let mut s = 1.0f32; let mut ao = 0.0f32; if self.h[o] > -20. { let gh = self.h[o].max(self.w[o]); let (mut h, mut x, mut y) = (gh + 1.5, i as f32, j as f32); for q in 1..190 { x += dx; y += dz; h += rise; if x < 1. || y < 1. || x > (N - 2) as f32 || y > (N - 2) as f32 || h > 720. { break; } let d = h - tp[y as usize * N + x as usize]; s = s.min(d / (2.5 + q as f32 * 0.2) * 0.5 + 0.5); if s <= 0. { break; } }
                for q in 0..12 { let a = q as f32 * 2.4; let r = 1. + q as f32 * 1.2; let u = clamp(i as f32 + cos(a) * r, 0., (N - 1) as f32) as usize; let v = clamp(j as f32 + sin(a) * r, 0., (N - 1) as f32) as usize; ao += clamp((tp[v * N + u] - gh) / (r * CELL), -0.2, 1.4); } } let _ = h0;
            self.nrm[o * 4 + 2] = (exp(-1.5 * (ao / 12.).max(0.)) * 255.) as u8; self.nrm[o * 4 + 3] = (clamp(s, 0., 1.) * 255.) as u8; }
    }
    /// 작은 지도 (256x256)
    pub fn map(&self) -> Vec<u8> { let m = 256; let mut o = vec![255u8; m * m * 4]; for j in 0..m { for i in 0..m { let q = (j * 4 + 2) * N + i * 4 + 2; let h = self.h[q]; let c = if self.w[q] > h && self.w[q] > 0. { [92, 178, 206] } else if h < 0. { let t = ss(h, -40., -1.); [lerp(38., 96., t) as u8, lerp(98., 190., t) as u8, lerp(150., 204., t) as u8] } else { let s = 0.62 + 0.38 * self.nrm[q * 4 + 3] as f32 / 255.; [(self.col[q * 4] as f32 * s) as u8, (self.col[q * 4 + 1] as f32 * s) as u8, (self.col[q * 4 + 2] as f32 * s) as u8] }; o[(j * m + i) * 4..(j * m + i) * 4 + 3].copy_from_slice(&c); } } o }
    /// 강을 따라 바람 고리를 놓을 자리
    pub fn river_points(&self) -> Vec<(V3, V3)> { let mut o = Vec::new(); for r in &self.riv { let n = 5; for k in 0..n { let t = (k as f32 + 0.8) / (n as f32 + 0.4) * (r.p.len() - 1) as f32; let i = t as usize; let (a, b) = (r.p[i], r.p[i + 1]); let f = t - i as f32; let (x, z) = (lerp(a[0], b[0], f) * S, lerp(a[1], b[1], f) * S); let d = v3((b[0] - a[0]) * S, b[2] - a[2], (b[1] - a[1]) * S).nrm(); o.push((v3(x, 0., z), d)); } } o }
}
fn bil(a: &[f32], x: f32, z: f32) -> f32 { let (u, v) = ((x / S + 1.) * 0.5 * (N - 1) as f32, (z / S + 1.) * 0.5 * (N - 1) as f32); if u < 0. || v < 0. || u >= (N - 1) as f32 || v >= (N - 1) as f32 { return -60.; } let (i, j) = (u as usize, v as usize); let (f, g) = (u - i as f32, v - j as f32); let o = j * N + i; (a[o] * (1. - f) + a[o + 1] * f) * (1. - g) + (a[o + N] * (1. - f) + a[o + N + 1] * f) * g }
