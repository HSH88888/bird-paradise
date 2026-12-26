//! 인형 새 모델: 몸, 부리, 눈, 볼, 날개, 꼬리, 발, 끈, 그리고 털
use crate::math::*;
use alloc::vec::Vec;
pub const NF: usize = 17;
pub const NP: usize = 11; // 0 몸 1,2 날개 3 꼬리 4,5 발 6 끈 7,8 눈 9 부리 10 볼
pub const SPAN: f32 = 0.92;
pub const TAIL: f32 = 0.86;
pub const CORD: f32 = 0.62;
const KM: f32 = 15.99;
pub static mut ST: [f32; 64] = [1.0; 64];
pub fn st(i: usize) -> f32 { unsafe { ST[i] } }
fn stc(i: usize) -> V3 { lin(st(i), st(i + 1), st(i + 2)) }
pub fn sy(y: f32) -> f32 { -0.88 + (y + 0.88) * st(1) }
fn isy(y: f32) -> f32 { -0.88 + (y + 0.88) / st(1) }
fn lin(r: f32, g: f32, b: f32) -> V3 { let f = |v: f32| pow((v / 255.0 + 0.055) / 1.055, 2.4); v3(f(r), f(g), f(b)) }

struct Wave { k: [V3; 12], p: [f32; 12] }
impl Wave {
    fn new(f: f32, seed: u32) -> Wave {
        let mut r = Rng(seed.wrapping_mul(2654435761) | 1); for _ in 0..9 { r.next(); }
        let mut w = Wave { k: [V3::default(); 12], p: [0.0; 12] };
        for i in 0..12 { w.k[i] = v3(r.n(), r.n(), r.n()).nrm() * (f * r.r(0.6, 1.4)); w.p[i] = r.r(0.0, 6.28); }
        w
    }
    fn at(&self, p: V3) -> f32 { let mut s = 0.0; for i in 0..12 { s += fsin(self.k[i].dot(p) + self.p[i]); } s * 0.408 }
}
pub struct Model {
    pub verts: Vec<f32>, pub tris: Vec<u32>, pub fur: Vec<f32>,
    pub eye: [V3; 2], pub cheek: [V3; 2], pub beak: V3, pub tail: V3, pub crown: V3,
}
pub const VS: usize = 12;
pub const FS: usize = 13;
struct Builder { m: Model, r: Rng, f1: [Wave; 3], f2: [Wave; 3], f3: [Wave; 3], cb: Wave, cb2: Wave, l1: Wave, l2: Wave }
struct Mesh { p: Vec<V3>, n: Vec<V3>, t: Vec<[u32; 3]> }
pub fn crease(az: f32) -> f32 { 0.235 - 0.055 * cos(az) }

/// 모양의 촘촘함. 낙원 섬처럼 새가 많을 때는 낮춘다
pub static mut RES: f32 = 1.;
fn sphere(nu: usize, nv: usize) -> Mesh {
    let q = unsafe { RES }; let (nu, nv) = (((nu as f32 * q) as usize).max(7), ((nv as f32 * q) as usize).max(10));
    let mut p = Vec::new(); let mut t = Vec::new();
    for i in 0..nu { let u = PI * i as f32 / (nu - 1) as f32; for j in 0..nv { let v = TAU * j as f32 / nv as f32; p.push(v3(sin(u) * sin(v), cos(u), sin(u) * cos(v))); } }
    for i in 0..nu - 1 { for j in 0..nv { let a = (i * nv + j) as u32; let b = (i * nv + (j + 1) % nv) as u32; let w = nv as u32; t.push([a, b, a + w]); t.push([b, b + w, a + w]); } }
    Mesh { n: Vec::new(), p, t }
}
fn normals(m: &mut Mesh) {
    m.n = alloc::vec![V3::default(); m.p.len()];
    for t in &m.t { let (a, b, c) = (m.p[t[0] as usize], m.p[t[1] as usize], m.p[t[2] as usize]); let f = (b - a).cross(c - a); for i in t { m.n[*i as usize] = m.n[*i as usize] + f; } }
    let mut c = V3::default(); for q in &m.p { c = c + *q; } c = c * (1.0 / m.p.len() as f32);
    let mut s = 0.0; for i in 0..m.p.len() { m.n[i] = m.n[i].nrm(); s += m.n[i].dot(m.p[i] - c); }
    if s < 0.0 { for n in m.n.iter_mut() { *n = *n * -1.0; } }
}
/// 도톰한 쿠션 모양 (날개, 꼬리)
fn pad(o: &dyn Fn(f32) -> (f32, f32), th: f32, nu: usize, nv: usize) -> Mesh {
    let q = unsafe { RES }; let (nu, nv) = (((nu as f32 * q) as usize).max(6), ((nv as f32 * q) as usize).max(20));
    let mut p = Vec::new(); let mut t = Vec::new(); let mut c = (0.0, 0.0);
    for j in 0..nv { let q = o(TAU * j as f32 / nv as f32); c.0 += q.0 / nv as f32; c.1 += q.1 / nv as f32; }
    for h in 0..2 { let s = if h == 0 { 1.0 } else { -1.0 };
        for i in 0..nu { let r = sin(PI * 0.5 * i as f32 / (nu - 1) as f32); for j in 0..nv { let q = o(TAU * j as f32 / nv as f32); let r4 = r * r * r * r; p.push(v3(c.0 + (q.0 - c.0) * r, s * th * sqrt(if r4 < 1.0 { 1.0 - r4 } else { 0.0 }), c.1 + (q.1 - c.1) * r)); } }
        for i in 0..nu - 1 { for j in 0..nv { let b0 = (h * nu * nv) as u32; let a = b0 + (i * nv + j) as u32; let b = b0 + (i * nv + (j + 1) % nv) as u32; let w = nv as u32; t.push([a, b, a + w]); t.push([b, b + w, a + w]); } } }
    let mut m = Mesh { p, n: Vec::new(), t }; normals(&mut m);
    let half = nu * nv; let cc = v3(c.0, 0.0, c.1);
    for h in 0..2 { let s = if h == 0 { 1.0 } else { -1.0 }; let mut a = 0.0; for i in h * half..(h + 1) * half { a += m.n[i].y * s; } if a < 0.0 { for i in h * half..(h + 1) * half { m.n[i] = m.n[i] * -1.0; } } }
    for i in 0..m.p.len() { if abs(m.p[i].y) < 0.012 { let mut o = m.p[i] - cc; o.y = 0.0; m.n[i] = (o.nrm() + m.n[i] * 0.4).nrm(); } }
    m
}
impl Builder {
    fn body(&self, d: V3) -> V3 {
        let r = 1.0 / sqrt((d.x / 1.02) * (d.x / 1.02) + (d.y / 1.04) * (d.y / 1.04) + (d.z / 0.98) * (d.z / 0.98));
        let mut p = d * r; let y = p.y;
        let k = 0.895 + 0.125 * ss(-y, -0.32, 0.25) - 0.03 * ss(y, 0.5, 1.0) + 0.055 * ss(-y, 0.18, 0.72);
        p.x *= k; p.z *= k; p.y *= 1.0 + 0.115 * ss(p.y, 0.45, 1.05);
        let c = p.y - crease(atan2(p.x, p.z));
        let dep = st(3) * 0.052 * gauss(c, 0.040) - 0.040 * gauss(c + 0.14, 0.13) - 0.012 * gauss(c - 0.12, 0.10);
        let bs = if p.z < 0.0 { 0.018 * gauss(p.x, 0.03) } else { 0.0 };
        p = p * (1.0 - dep - bs + 0.012 * self.l1.at(d) + 0.004 * self.l2.at(d));
        if p.y < -0.70 { p.y = -0.70 + (p.y + 0.70) * 0.55; }
        let h = 1. + (st(2) - 1.) * ss(p.y, 0.05, 0.50); p.x *= st(0) * h; p.z *= st(0) * h; p.y = sy(p.y); p
    }
    fn vert(&mut self, p: V3, n: V3, c: V3, part: usize, k: f32, mat: f32) { self.m.verts.extend_from_slice(&[p.x, p.y, p.z, n.x, n.y, n.z, c.x, c.y, c.z, part as f32, k, mat]); }
    fn mesh(&mut self, m: &Mesh, part: usize, mat: f32, f: &dyn Fn(V3) -> (V3, V3, f32)) {
        let b = (self.m.verts.len() / VS) as u32;
        for i in 0..m.p.len() { let (p, c, k) = f(m.p[i]); self.vert(p, m.n[i], c, part, k, mat); }
        for t in &m.t { self.m.tris.extend_from_slice(&[b + t[0], b + t[1], b + t[2]]); }
    }
    fn strand(&mut self, r: V3, d: V3, n: V3, c: V3, part: usize, k: f32) { self.m.fur.extend_from_slice(&[r.x, r.y, r.z, d.x, d.y, d.z, n.x, n.y, n.z, c.x, c.y, c.z, part as f32 * 32.0 + k]); }
    /// 표면에 고르게 털 심기. f 는 (색, 길이배율, 뿌리좌표, 뼈위치) 를 돌려주며 None 이면 심지 않음
    fn fur(&mut self, m: &Mesh, count: usize, len: f32, part: usize, comb: V3, tuft: f32, cv: f32, f: &dyn Fn(V3) -> Option<(V3, f32, V3, f32)>) {
        let mut cum = Vec::with_capacity(m.t.len()); let mut s = 0.0;
        for t in &m.t { let a = m.p[t[0] as usize]; s += (m.p[t[1] as usize] - a).cross(m.p[t[2] as usize] - a).len(); cum.push(s); }
        let mut ti = 0;
        for i in 0..count {
            let q = s * (i as f32 + self.r.f()) / count as f32; while ti < cum.len() - 1 && cum[ti] < q { ti += 1; }
            let t = m.t[ti]; let u = sqrt(self.r.f()); let v = self.r.f(); let w = [1.0 - u, u * (1.0 - v), u * v];
            let mut p = V3::default(); let mut n = V3::default(); for j in 0..3 { p = p + m.p[t[j] as usize] * w[j]; n = n + m.n[t[j] as usize] * w[j]; } let n = n.nrm();
            if let Some((col, lm, root, k)) = f(p) {
                let wf = |w: &[Wave; 3]| v3(w[0].at(p), w[1].at(p), w[2].at(p));
                let mut d = n + comb + (wf(&self.f1) * 0.10 + wf(&self.f2) * 0.18 + wf(&self.f3) * 0.36) * tuft;
                d = d + v3(self.r.n(), self.r.n(), self.r.n()) * 0.30; let dn = d.dot(n) - 0.42; if dn < 0.0 { d = d - n * dn; }
                let cb = self.cb.at(p); let l = len * lm * self.r.r(0.6, 1.15) * (1.0 + 0.16 * cb * tuft);
                let c = 1.0 + cv * self.r.n() + 0.05 * tuft * (cb + self.cb2.at(p)); let c = clamp(c, 0.3, 1.7);
                self.strand(root, d.nrm() * l, n, col * c, part, k);
            }
        }
    }
}
fn spow(v: f32, k: f32) -> f32 { sgn(v) * pow(abs(v), k) }

pub fn build(density: f32) -> Model {
    let w3 = |f: f32, s: u32| [Wave::new(f, s), Wave::new(f, s + 1), Wave::new(f, s + 2)];
    let z = V3::default();
    let mut b = Builder { m: Model { verts: Vec::new(), tris: Vec::new(), fur: Vec::new(), eye: [z; 2], cheek: [z; 2], beak: z, tail: z, crown: z }, r: Rng(77231),
        f1: w3(11., 20), f2: w3(30., 30), f3: w3(75., 40), cb: Wave::new(26., 50), cb2: Wave::new(60., 51), l1: Wave::new(3.2, 3), l2: Wave::new(8., 4) };
    let n_ = |x: f32| (x * density) as usize;
    let white = stc(16); let belly = stc(19); let must = stc(22); let brown = stc(25); let beak = stc(28); let tailc = stc(54); let foot = stc(57); let blush = stc(31);
    let es = st(7); let kn = st(39); let cordc = lin(226., 214., 188.);
    // 몸
    let mut m = sphere(80, 150); let p: Vec<V3> = m.p.iter().map(|d| b.body(*d)).collect(); m.p = p; normals(&mut m);
    let bel = |r: V3| { if st(40) > 0. && r.z > 0. { let (a, d) = (r.x / (0.66 * st(0)), (isy(r.y) + 0.36) / 0.66); ss(-(a * a + d * d) - 0.05 * sin(r.x * 40.) * sin(r.y * 33.), -1.06, -0.94) } else { 0. } };
    let (pk, pc) = (st(49) as i32, stc(50)); let (pw1, pw2) = (Wave::new(9., 61), Wave::new(15., 62)); let by = st(0);
    let pat = |r: V3, c: V3| -> V3 { let y = isy(r.y); let x = r.x / by; let z = r.z / by; let wob = 0.015 * sin(r.x * 31.) * sin(r.z * 27.); let t = match pk {
        1 => { if z < 0. { 0. } else { let e = |s: f32| { let (a, d) = ((x - s * 0.33 * st(37)) / 0.36, (y - 0.50) / 0.35); a * a + d * d }; ss(-e(1.).min(e(-1.)) + wob * 6., -1.08, -0.94) } }
        2 => ss(y + 0.10 * z + wob, 0.66, 0.71), 3 => ss(pw1.at(r), 0.55, 0.68) * ss(-y, -0.22, -0.10), 4 => ss(sin(y * 17. + 1.2 * z + wob * 20.), 0.10, 0.45) * ss(-y, -0.16, -0.06), 5 => ss(-abs(y - 0.545 - 0.05 * (abs(x) - 0.45)) + wob, -0.125, -0.10) * ss(z, -0.55, -0.45),
        6 => ss(-y + wob, -0.30, 0.75), 7 => ss(-z + 0.22 * (y - 0.2) * 0. - 0.55 * ss(y, 0.62, 0.80) * -1. + wob, 0.02, 0.08), 8 => ss(pw2.at(r), 0.2, 1.1) * 0.75, _ => 0. }; c * (1. - t) + pc * t };
    let sc = st(53);
    b.mesh(&m, 0, 0.0, &|p| { let t = bel(p); (p, if t > 0.5 { belly } else { pat(p, white) }, 0.0) });
    let eye = [b.body(v3(0.468 * st(37), 0.545, 0.74).nrm()), b.body(v3(-0.468 * st(37), 0.545, 0.74).nrm())];
    let chk = [b.body(v3(0.700 * (0.5 + 0.5 * st(37)), 0.445 - 0.10 * (es * st(9) - 1.), 0.60).nrm()), b.body(v3(-0.700 * (0.5 + 0.5 * st(37)), 0.445 - 0.10 * (es * st(9) - 1.), 0.60).nrm())];
    let bk = b.body(v3(0.0, 0.560, 0.89).nrm());
    b.m.eye = eye; b.m.cheek = chk; b.m.beak = bk; b.m.tail = b.body(v3(0.0, -0.42, -1.0).nrm()); b.m.crown = b.body(v3(0.0, 0.95, -0.30).nrm());
    let axes = |c: V3| { let e1 = v3(0., 1., 0.).cross(c).nrm(); let e2 = c.cross(e1).nrm(); let s = sgn(c.x); let ux = e1 * 0.80 + e2 * (s * 0.60); (ux, c.nrm().cross(ux)) };
    b.fur(&m, n_(170000. * st(6)), 0.031 * st(4), 0, v3(0., -0.10 * st(4), 0.), st(5), 0.07, &|r| {
        let ed = |e: V3| { let q = r - e; let e1 = v3(0., 1., 0.).cross(e).nrm(); let a = q.dot(e1) / (es * st(8)); let b = q.y / (es * st(9)); let z = (q - e1 * q.dot(e1)).z / es; sqrt(a * a + b * b + z * z * 0.4) }; let de = { let a = ed(eye[0]); let c = ed(eye[1]); if a < c { a } else { c } }; if de < 0.120 { return None; }
        let db = if r.z < 0.0 { 9.0 } else { { let (a, c) = (0.245 * st(10), 0.165 * st(11)); sqrt((r.x / a) * (r.x / a) + ((r.y - bk.y) / c) * ((r.y - bk.y) / c)) } }; if db < 0.86 { return None; }
        for c in chk { let q = r - c; if q.dot(q) < 0.05 { let (ux, uy) = axes(c); let (a, d) = (q.dot(ux) / 0.105, q.dot(uy) / 0.074); if a * a + d * d < 1.35 { return None; } } }
        let cr = st(3).min(1.) * gauss(isy(r.y) - crease(atan2(r.x, r.z)), 0.030);
        let ao = (1.0 - 0.55 * cr) * (1.0 - 0.35 * exp(-(de - 0.120) / 0.035)) * (1.0 - 0.35 * exp(-(db - 0.86) / 0.14));
        let w = 0.05 * ss(r.y, 0.4, 0.95); let c = v3(white.x, white.y * (1.0 - 0.4 * w), white.z * (1.0 - 1.6 * w));
        let c = if st(40) > 0. && r.z > 0. { let (a, d) = (r.x / (0.66 * st(0)), (isy(r.y) + 0.36) / 0.66); let t = ss(-(a * a + d * d) - 0.05 * sin(r.x * 40.) * sin(r.y * 33.), -1.06, -0.94); c * (1. - t) + belly * t } else { c };
        let t = bel(r); let c = pat(r, c) * (1. - t) + belly * t; let mut ao = ao; if sc > 0. { let u = atan2(r.x, r.z) * 26. / TAU; let v = r.y * 7.5; let row = floor(v); let x = u + if (row as i32) & 1 == 0 { 0.5 } else { 0. }; let x = x - floor(x) - 0.5; let y = v - row; let d = y - (0.25 + 1.6 * x * x); ao *= 1. - 0.42 * ss(-abs(d), -0.16, 0.) - 0.10 * ss(d, 0., 0.7); } if kn > 0. { let u = atan2(r.x, r.z) * 48. / TAU; let v = r.y * 13.; let x = abs(u - floor(u) - 0.5); let q = v - x * 1.1; let q = abs(q - floor(q) - 0.5) * 2.; ao *= 1. - kn * (0.62 * ss(q, 0.60, 1.0) + 0.45 * ss(x, 0.40, 0.5) + 0.40 * ss(-x, -0.07, 0.)); }
        let c = c * ao;
        Some((c, (1.0 - 0.25 * cr) * (1.0 - 0.30 * exp(-(de - 0.120) / 0.05)), r, 0.0))
    });
    // 볼: 자수 실
    for c in chk {
        let (ux, uy) = axes(c); let nl = c.nrm();
        for i in 0..26 { let row = -0.97 + 1.94 * i as f32 / 25.0; let l = 0.105 * sqrt(1.0 - row * row);
            for _ in 0..n_(90.) { let a = b.r.r(-l, l * 0.8); let w = c + ux * a + uy * (row * 0.074); let h = 1. + (st(2) - 1.) * ss(isy(w.y), 0.05, 0.50); let dir = v3(w.x / (st(0) * h), isy(w.y), w.z / (st(0) * h)).nrm(); let q = b.body(dir) + dir * (0.02 * (st(4) - 1.).max(0.)) + dir * (0.012 + 0.006 * (1.0 - row * row)); let k = 1.0 + 0.10 * sin(row * 46.0) + 0.10 * b.r.n(); b.strand(q, ux * 0.038 + dir * 0.002, dir, blush * k, 10, 0.0); } }
        let mut m = sphere(12, 24); for q in m.p.iter_mut() { *q = c + ux * (q.x * 0.105) + uy * (q.y * 0.074) + nl * (q.z * 0.008); } normals(&mut m); b.mesh(&m, 10, 3.0, &|p| (p, blush * 0.9, 0.0));
    }
    // 눈
    for i in 0..2 { let e = eye[i]; let nl = v3(e.x, e.y * 0.6, e.z).nrm(); let e1 = v3(0., 1., 0.).cross(nl).nrm(); let e2 = nl.cross(e1); let mut m = sphere(36, 60); for q in m.p.iter_mut() { *q = e - nl * (0.022 * es) + (e1 * (q.x * st(8)) + e2 * (q.y * st(9)) + nl * q.z) * (0.117 * es); } normals(&mut m); let ir = stc(34);
        b.mesh(&m, 7 + i, 1.0, &|p| { let q = p - e; let a = q.dot(e1) / (0.117 * es * st(8)); let d = q.dot(e2) / (0.117 * es * st(9)); let r = sqrt(a * a + d * d); let c = v3(0.02, 0.017, 0.02); if st(38) > 0. && q.dot(nl) > 0. { let t = ss(r, 0.50, 0.56) * (1. - ss(r, 0.86, 0.93)); let rr = 0.75 + 0.25 * sin(atan2(a, d) * 22.) ; (p, c + ir * (t * 7. * rr * (1.0 - 0.55 * d)), 0.0) } else { (p, c, 0.0) } }); }
    // 부리
    let rot = |p: V3| { let (c, s) = (cos(0.30), sin(0.30)); v3(p.x, c * p.y + s * p.z, -s * p.y + c * p.z) }; let irot = |p: V3| { let (c, s) = (cos(0.30), sin(0.30)); v3(p.x, c * p.y - s * p.z, s * p.y + c * p.z) };
    let bo = bk + v3(0., 0., 0.02); let mut m = sphere(72, 100);
    for q in m.p.iter_mut() { let ax = abs(q.x); let mut p = v3(sgn(q.x) * pow(ax, 0.82) * 0.243, spow(q.y, 0.93) * 0.172 * (1.0 - 0.42 * pow(ax, 1.3)), q.z * 0.215 * (1.0 - 0.12 * ax * ax));
        let sm = if p.z > -0.02 { gauss(p.y + 0.040 - 0.03 * (p.x / 0.28) * (p.x / 0.28), 0.016) } else { 0.0 }; p = p * (1.0 - 0.075 * sm); *q = rot(v3(p.x * st(10), p.y * st(11), p.z * st(12))) + bo; }
    normals(&mut m); let seam = |r: V3| { let l = irot(r - bo); let l = v3(l.x / st(10), l.y / st(11), l.z / st(12)); if l.z > -0.02 { gauss(l.y + 0.040 - 0.03 * (l.x / 0.28) * (l.x / 0.28), 0.013) } else { 0.0 } };
    b.mesh(&m, 9, 0.0, &|p| (p, beak * (1.0 - 0.72 * seam(p)), 0.0));
    b.fur(&m, n_(22000.), 0.020, 9, v3(0., -0.35, 0.), 0.5, 0.13, &|r| if r.z < bk.z - 0.14 { None } else { Some((beak * (1.0 - 0.72 * seam(r)), 1.0, r, 0.0)) });
    // 날개
    let wing = |a: f32| { let (c, s) = (cos(a), sin(a)); let sp = SPAN * (0.5 + 0.5 * spow(c, 0.72)); let w = 0.30 + 0.10 * ss(sp, 0.0, 0.6) - 0.10 * ss(sp, 0.65, 0.95); (sp, spow(s, 0.78) * w - 0.16 * pow(sp / SPAN, 1.5)) };
    let m = pad(&wing, 0.085, 16, 80); let l2 = Wave::new(24., 9);
    let wc = |p: V3| { let t = ss(p.x + 0.10 * (p.z + 0.1) + 0.010 * l2.at(p), 0.505, 0.535); must * (1.0 - t) + brown * t };
    for part in 1..3 { b.mesh(&m, part, 0.0, &|p| (v3(0., p.y, p.z), wc(p), clamp(p.x / SPAN, 0., 1.) * KM)); b.fur(&m, n_(34000. * st(6)), 0.036 * (0.4 + 0.6 * st(4)), part, v3(0.75, 0., -0.15), 0.9, 0.13, &|r| Some((wc(r), 1.0, v3(0., r.y, r.z), clamp(r.x / SPAN, 0., 1.) * KM))); }
    // 꼬리
    let tail = |a: f32| { let (c, s) = (cos(a), sin(a)); let sp = TAIL * (0.5 + 0.5 * spow(c, 0.75)); (sp, spow(s, 0.8) * (0.10 + 0.13 * ss(sp, 0., 0.75))) };
    let m = pad(&tail, 0.070, 14, 60); b.mesh(&m, 3, 0.0, &|p| (v3(0., p.y, p.z), tailc, clamp(p.x / TAIL, 0., 1.) * KM)); b.fur(&m, n_(17000. * st(6)), 0.032 * (0.4 + 0.6 * st(4)), 3, v3(0.8, 0., 0.), 0.9, 0.13, &|r| Some((tailc, 1.0, v3(0., r.y, r.z), clamp(r.x / TAIL, 0., 1.) * KM)));
    // 발
    for part in 4..6 { for (an, rx, rz, ry, off) in [(0.0f32, 0.105f32, 0.18f32, 0.062f32, 0.11f32), (1.1, 0.095, 0.165, 0.06, 0.11), (-1.1, 0.095, 0.165, 0.06, 0.11), (0., 0.15, 0.13, 0.062, 0.)] {
            let mut m = sphere(14, 26); for q in m.p.iter_mut() { let tp = if off > 0. { 1.0 - 0.45 * clamp(q.z, 0., 1.) } else { 1.0 }; let p = v3(q.x * rx * tp, q.y * ry, q.z * rz + off); let (c, s) = (cos(an), sin(an)); *q = v3(p.x * c + p.z * s, p.y - 0.085 - st(48), -p.x * s + p.z * c + 0.05); }
            normals(&mut m); b.mesh(&m, part, 0.0, &|p| (p, foot * 0.85, 0.0)); b.fur(&m, n_(1800.), 0.016, part, v3(0., 0., 0.2), 0.4, 0.12, &|r| Some((foot * 0.85, 1.0, r, 0.0))); }
        let mut m = sphere(10, 16); for q in m.p.iter_mut() { *q = v3(q.x * 0.05, q.y * (0.10 + st(48) * 0.55) - st(48) * 0.5, q.z * 0.05 - 0.02); } normals(&mut m); b.mesh(&m, part, 3.0, &|p| (p, foot * 0.8, 0.0)); }
    let cr = st(15) as i32; if cr == 1 || cr >= 3 { let c0 = b.m.crown; let ear = [b.body(v3(0.42, 0.80, 0.12).nrm()), b.body(v3(-0.42, 0.80, 0.12).nrm())]; let lm = [1., 1., 1., 2.0, 1.25, 0.95][cr.min(5) as usize]; for i in 0..n_(if cr == 5 { 9000. } else { 5200. * lm }) { let k = if cr == 4 { if i % 2 == 0 { 0.7 } else { -0.7 } } else if cr == 5 { 0. } else { (i % 3) as f32 - 1. }; let c = if cr == 4 { ear[(i % 2) as usize] } else if cr == 5 { c0 + v3(0., 0.02, 0.44 - 0.17 * (i % 5) as f32) } else { c0 }; let j = v3(b.r.n(), b.r.n(), b.r.n()); let t = b.r.f(); let d = if cr == 3 { v3(k * 0.16, 0.95, -0.30 - 0.22 * abs(k)).nrm() } else if cr == 5 { v3(0., 1., 0.1) } else { v3(k * 0.42, 0.9, -0.30 + 0.30 * (1. - abs(k))).nrm() }; let ro = c + v3(k * 0.03, -0.03, 0.02) + d * (t * 0.27 * lm) + j * (0.030 * (1.15 - t)); let l = b.r.r(0.07, 0.15); b.strand(ro, (d + j * 0.16).nrm() * l, (d * 0.3 + v3(j.x, 0.2, j.z)).nrm(), stc(42) * (1. + 0.12 * j.y), 0, 0.0); } }
    // 머리 끈
    if st(15) == 0. { for side in [1.0f32, -1.0] { let n = 56; let b0 = (b.m.verts.len() / VS) as u32;
        for i in 0..n { let a = i as f32 / (n - 1) as f32; let s = CORD * pow(sin(PI * 0.5 * a), 0.9); let q = clamp(s / CORD, 0., 1.); let w = side * 0.085 * pow(clamp(sin(PI * pow(q, 1.7)), 0., 1.), 0.8);
            for j in 0..7 { let r = TAU * j as f32 / 7.0; let br = 1.0 + 0.16 * sin(i as f32 * 1.9 + r * 2.0); b.vert(v3(0., sin(r) * 0.0145, w + cos(r) * 0.0145), v3(0., sin(r), cos(r)), cordc * br, 6, q * KM, 3.0); } }
        for i in 0..n - 1 { for j in 0..7 { let a = b0 + (i * 7 + j) as u32; let c = b0 + (i * 7 + (j + 1) % 7) as u32; b.m.tris.extend_from_slice(&[a, c, a + 7, c, c + 7, a + 7]); } } }
    }
    // 털 순서를 섞어 두면 앞에서부터 일부만 그려도 고르게 보인다 (성능 조절용)
    let n = b.m.fur.len() / FS; for i in (1..n).rev() { let j = (b.r.next() as usize) % (i + 1); if i != j { for q in 0..FS { b.m.fur.swap(i * FS + q, j * FS + q); } } }
    b.m
}
