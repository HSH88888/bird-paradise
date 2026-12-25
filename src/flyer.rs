//! 새 한 마리의 몸짓: 날갯짓, 기울기, 앉기, 눈 깜빡임
use crate::{math::*, model::*};
pub struct Flyer { pub pos: V3, pub yaw: f32, pub pitch: f32, pub roll: f32, pub amp: Spring, pub air: Spring, pub sq: Spring, pub cx: Spring, pub cy: Spring, pub tail: Spring, pub hop: f32, pub hv: f32, pub ph: f32, pub effort: f32, pub blink: f32, nb: f32, pub happy: f32, pub gape: f32, pub spin: f32, pub spinv: f32, pub t: f32, /** 몸 크기 */ pub sc: f32, pub st: [f32; 64], rng: Rng }
impl Flyer {
    pub fn new(st: [f32; 64], seed: u32) -> Flyer { let s = Spring::new; Flyer { pos: V3::default(), yaw: 0., pitch: 0., roll: 0., amp: s(0., 40., 11.), air: s(0., 60., 13.), sq: s(1., 260., 13.), cx: s(0.98, 90., 7.), cy: s(0., 70., 5.), tail: s(0.25, 70., 9.), hop: 0., hv: 0., ph: 0., effort: 0.5, blink: 0., nb: 1.5, happy: 0., gape: 0., spin: 0., spinv: 0., t: 0., sc: 1., st, rng: Rng(seed * 7919 + 13) } }
    pub fn jump(&mut self, v: f32) { if self.hop <= 0.01 { self.hv = v; self.sq.v += 5.; } }
    /// dt 만큼 몸짓을 진행. 날갯짓이 가장 아래로 내려온 순간이면 true (소리용)
    pub fn step(&mut self, dt: f32) -> bool {
        self.t += dt; let p0 = self.ph; self.ph += dt * TAU * (1.9 + 1.7 * self.effort); let beat = floor(self.ph / TAU + 0.25) > floor(p0 / TAU + 0.25) && self.amp.x > 0.35; if self.ph > 1000. { self.ph -= floor(self.ph / TAU) * TAU; }
        self.amp.step(dt); self.air.step(dt); self.sq.step(dt); self.sq.x = clamp(self.sq.x, 0.6, 1.4); let fl = self.air.t > 0.5; self.cx.t = if fl { 1.15 + 0.12 * sin(self.t * 13.) } else { 0.98 }; self.cy.t = if fl { -1.4 + 0.25 * sin(self.t * 5.1) } else { 0. }; self.tail.t = if fl { 0.0 - 0.15 * self.amp.x * sin(self.ph - 0.6) + clamp(self.pitch, -0.6, 0.6) * 0.5 } else { 0.25 }; self.cx.step(dt); self.cy.step(dt); self.tail.step(dt);
        self.nb -= dt; if self.nb < 0. { self.nb = self.rng.r(1.6, 4.5); self.blink = 1.; } self.blink = (self.blink - dt * 7.).max(0.); self.happy = (self.happy - dt * 0.6).max(0.); self.gape = (self.gape - dt * 4.).max(0.);
        if self.spin > 0. { self.spin = (self.spin - self.spinv * dt).max(0.); }
        if self.hv != 0. || self.hop > 0. { self.hv -= 22. * dt; self.hop += self.hv * dt; if self.hop <= 0. { self.hop = 0.; if self.hv < -1. { self.sq.v += self.hv * 1.1; } self.hv = 0.; } }
        beat
    }
    pub fn eye(&self, m: &Model, i: usize) -> [f32; 4] { let b = sin(PI * clamp(self.blink, 0., 1.)); let e = m.eye[i]; let n = v3(e.x, e.y * 0.6, e.z).nrm(); let e = e - n * (0.022 * self.st[7]); [e.x, e.y, e.z, b.max(ss(self.happy, 0., 0.25))] }
    /// 뼈대 표. 몸 가운데가 원점이다
    pub fn table(&self, m: &Model, t: &mut [f32]) {
        let st = |i: usize| self.st[i]; let sy = |y: f32| -0.88 + (y + 0.88) * self.st[1]; let air = clamp(self.air.x, 0., 1.); let sq = self.sq.x * (1. + 0.02 * air * self.amp.x * sin(self.ph - 0.8)); let w = 1. / sqrt(sq); let br = 1. + 0.008 * sin(self.t * 2.4) * (1. - air);
        let b = M3::ry(self.yaw) * M3::rx(-(self.pitch * 0.8 - 0.20 * air)) * M3::rz(self.roll + self.spin) * M3::diag(w * br * self.sc, sq * self.sc, w * br * self.sc); let mut o = v3(0., self.hop - 0.11 * air * self.amp.x * sin(self.ph - 0.35), 0.); o.y -= (1. - sq) * 0.76 * self.sc * (1. - air);
        o.y += st(48) * self.sc * (1. - air); let mut put = |p: usize, k: usize, r: M3, tr: V3| { let q = b * r; let c = b.v(tr) + o; let i = (p * NF + k) * 12; let a = &q.0; t[i..i + 12].copy_from_slice(&[a[0], a[1], a[2], c.x, a[3], a[4], a[5], c.y, a[6], a[7], a[8], c.z]); };
        let id = M3::diag(1., 1., 1.); let ds = 1. / (NF - 1) as f32; for k in 0..NF { put(0, k, id, V3::default()); }
        let a = self.amp.x; let ph = self.ph; let gl = 1. - a; let (wa, bn, sw, tw) = (lerp(-0.62, 0.14 + 0.16 * gl + 0.80 * a * sin(ph), air), lerp(-0.12, -0.06 + 0.10 * gl + 0.34 * a * sin(ph - 1.05), air), lerp(0.98, 0.12 + 0.10 * cos(ph) * a, air), 0.38 * a * cos(ph) * air);
        for (p, sd) in [(1usize, 1.0f32), (2, -1.0)] { let root = v3(sd * 0.80 * st(0), sy(0.27), -0.20 * st(0)); let mir = M3::diag(sd, 1., 1.); let wa = wa + sd * self.roll * -0.10 * air; let mut q = V3::default(); for k in 0..NF { let s = k as f32 * ds; let r = M3::ry(sw) * M3::rz(wa + bn * s * 1.6) * M3::rx(tw * s - 0.10); put(p, k, mir * r * M3::diag(st(13), st(13), st(13)), root + mir.v(q)); q = q + (M3::ry(sw) * M3::rz(wa + bn * s * 1.6)).v(v3(SPAN * ds * st(13), 0., 0.)); } }
        let root = m.tail + v3(0., 0.02, 0.10); let mut q = V3::default(); for k in 0..NF { let s = k as f32 * ds; let r = M3::ry(PI * 0.5 + self.roll * 0.3 * s) * M3::rz(self.tail.x * (1. + 0.25 * s)); put(3, k, r * M3::diag(1., 1., 0.75 + 0.25 * st(14)), root + q); q = q + r.v(v3(TAIL * ds * st(14), 0., 0.)); }
        for (p, sd) in [(4usize, 1.0f32), (5, -1.0)] { let r = M3::ry(sd * 0.18) * M3::rx(1.25 * air); for k in 0..NF { put(p, k, r, v3(sd * 0.34 * sqrt(st(0)), -0.76 + 0.10 * air, 0.52 * sqrt(st(0)) - 0.10 * air)); } }
        let root = m.crown - v3(0., 0.03, 0.); let mut q = V3::default(); for k in 0..NF { let s = k as f32 * ds; let c = 1.6 * clamp(s * 2.2, 0., 1.); let r = M3::ry(0.15 + self.cy.x) * M3::rz(PI * 0.5 + self.cx.x * c); put(6, k, r, root + q); q = q + r.v(v3(CORD * ds, 0., 0.)); }
    }
}
/// 각도 차이 (-π..π)
pub fn adiff(a: f32, b: f32) -> f32 { let d = a - b; d - floor((d + PI) / TAU) * TAU }
