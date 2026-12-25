//! 나무, 할아버지 나무, 둥지, 바람 고리의 모양 만들기
use crate::math::*; use crate::island::{vn, r1};
use alloc::vec::Vec;
#[derive(Default)] pub struct Mesh { pub v: Vec<f32>, pub t: Vec<u32> }
fn n3(p: V3, f: f32, s: i32) -> f32 { (vn(p.x * f + p.z * 0.7, p.y * f + 31., s) + vn(p.z * f + 17., p.y * f * 0.8 - p.x * 0.6, s + 5)) * 0.5 }
impl Mesh {
    /// 울퉁불퉁한 솜뭉치. 정점: 위치 3, 방향 3, 명암, 종류
    pub fn blob(&mut self, c: V3, r: V3, nu: usize, nv: usize, bump: f32, kind: f32, dark: (f32, f32), seed: i32) {
        let b = (self.v.len() / 8) as u32; for i in 0..=nu { let u = PI * i as f32 / nu as f32; for j in 0..nv { let a = TAU * (j as f32 + 0.5 * (i % 2) as f32) / nv as f32; let d = v3(sin(u) * cos(a), cos(u), sin(u) * sin(a)); let k = 1. + bump * (n3(d, 2.6, seed) - 0.5) * 2.; let p = c + v3(d.x * r.x, d.y * r.y, d.z * r.z) * k; let n = v3(d.x / r.x, d.y / r.y, d.z / r.z).nrm(); let s = lerp(dark.0, dark.1, ss(d.y, -0.9, 0.7)); self.v.extend_from_slice(&[p.x, p.y, p.z, n.x, n.y, n.z, s, kind]); } }
        self.strip(b, nu, nv);
    }
    fn strip(&mut self, b: u32, nu: usize, nv: usize) { let w = nv as u32; for i in 0..nu as u32 { for j in 0..w { let (a, c) = (b + i * w + j, b + i * w + (j + 1) % w); self.t.extend_from_slice(&[a, a + w, c, c, a + w, c + w]); } } }
    /// 길을 따라 굵기가 변하는 관 (줄기와 가지). st 는 한 정점의 추가 값 두 개 또는 색 세 개
    pub fn tube(&mut self, path: &[(V3, f32)], nv: usize, ex: &[f32], flare: f32) {
        let st = 6 + ex.len(); let b = (self.v.len() / st) as u32; let m = path.len(); for i in 0..m { let (p, r) = path[i]; let d = (path[(i + 1).min(m - 1)].0 - path[i.saturating_sub(1)].0).nrm(); let e1 = if abs(d.y) > 0.95 { v3(1., 0., 0.) } else { v3(0., 1., 0.).cross(d).nrm() }; let e1 = (e1 - d * e1.dot(d)).nrm(); let e2 = d.cross(e1);
            for j in 0..nv { let a = TAU * j as f32 / nv as f32; let k = 1. + flare * (0.16 * sin(a * 5. + 1.) + 0.10 * sin(a * 9. + i as f32 * 0.35)) * lerp(1., 0.35, i as f32 / m as f32); let n = e1 * cos(a) + e2 * sin(a); let q = p + n * (r * k); self.v.extend_from_slice(&[q.x, q.y, q.z, n.x, n.y, n.z]); self.v.extend_from_slice(ex); } }
        self.strip(b, m - 1, nv);
    }
    pub fn torus(&mut self, c: V3, r: f32, w: f32, nu: usize, nv: usize, col: V3, rough: f32) { let b = (self.v.len() / 9) as u32; for i in 0..=nu { let a = TAU * i as f32 / nu as f32; for j in 0..nv { let u = TAU * j as f32 / nv as f32; let k = 1. + rough * (r1(i as i32 % nu as i32, j as i32, 5) - 0.5); let n = v3(cos(a) * cos(u), sin(u), sin(a) * cos(u)); let p = c + v3(cos(a) * r, 0., sin(a) * r) + n * (w * k); let q = col * (1. + rough * (r1(j as i32, i as i32 % nu as i32, 9) - 0.5)); self.v.extend_from_slice(&[p.x, p.y, p.z, n.x, n.y, n.z, q.x, q.y, q.z]); } } self.strip(b, nu, nv); }
}
/// 동그란 나무. lod 0 = 가까이, 1 = 멀리
pub fn pompom(lod: usize) -> Mesh { let mut m = Mesh::default(); let (a, b) = if lod == 0 { (9, 14) } else { (4, 7) };
    m.tube(&[(v3(0., -1., 0.), 0.62), (v3(0.05, 1.5, 0.), 0.42), (v3(0., 5., 0.05), 0.34)], if lod == 0 { 7 } else { 4 }, &[1.0, 0.0], 0.3);
    m.blob(v3(0., 7.2, 0.), v3(3.7, 3.4, 3.7), a, b, 0.22, 1., (0.45, 1.12), 3); if lod == 0 { m.blob(v3(2.2, 6.0, 0.9), v3(2.2, 1.9, 2.2), 7, 10, 0.24, 1., (0.42, 1.02), 7); m.blob(v3(-1.8, 6.3, 1.6), v3(2.3, 2.0, 2.3), 7, 10, 0.24, 1., (0.42, 1.04), 11); m.blob(v3(-0.4, 6.1, -2.3), v3(2.3, 2.0, 2.2), 7, 10, 0.24, 1., (0.42, 1.0), 13); m.blob(v3(0.7, 9.6, -0.3), v3(2.2, 1.8, 2.2), 7, 10, 0.24, 1., (0.75, 1.18), 17); }
    else { m.blob(v3(1.9, 6.0, 0.6), v3(2.3, 2.0, 2.3), 3, 6, 0.2, 1., (0.42, 1.02), 7); m.blob(v3(-1.7, 6.2, -0.6), v3(2.4, 2.1, 2.4), 3, 6, 0.2, 1., (0.42, 1.04), 11); } m }
/// 눈 덮인 뾰족 나무
pub fn conifer(lod: usize) -> Mesh { let mut m = Mesh::default(); let nv = if lod == 0 { 13 } else { 7 }; m.tube(&[(v3(0., -1., 0.), 0.5), (v3(0., 3., 0.), 0.36)], 5, &[1.0, 0.0], 0.2); let k = if lod == 0 { 5 } else { 3 };
    for i in 0..k { let u = i as f32 / k as f32; let y = 1.7 + 9.4 * u; let r = 3.6 * (1. - u * 0.80); let hh = 13.4 / k as f32 * 1.45; let b = (m.v.len() / 8) as u32; let rows = [(0.18f32, 0.10f32, 0.30f32, 1.0f32), (1.0, 0.0, 0.55, 1.0), (0.86, 0.13, 0.96, 2.0), (0.40, 0.62, 1.05, 2.0), (0.0, 1.0, 1.12, 2.0)]; for (q, (rr, yy, s, kd)) in rows.iter().enumerate() { for j in 0..nv { let a = TAU * (j as f32 + i as f32 * 0.37) / nv as f32; let w = 1. + 0.20 * (r1(j as i32, i as i32, 3) - 0.5) * 2. * rr; let n = v3(cos(a), if q == 0 { -0.8 } else { 0.62 }, sin(a)).nrm(); m.v.extend_from_slice(&[cos(a) * r * rr * w, y + hh * yy - 0.35 * rr * (r1(j as i32, i as i32, 4)), sin(a) * r * rr * w, n.x, n.y, n.z, *s, if *kd > 1.5 && r1(j as i32, i as i32, 6) < 0.92 { 2. } else { 1. }]); } } m.strip(b, 4, nv); } m }
pub fn puff() -> Mesh { let mut m = Mesh::default(); m.blob(v3(0., 0., 0.), v3(1., 0.86, 1.), 12, 18, 0.26, 1., (0.40, 1.15), 23); m }
/// 할아버지 나무: (줄기와 가지, 잎뭉치 자리들). 둥지는 앞쪽 가지 끝
pub fn grand(b: V3, nest: V3, crown: &[[f32; 3]; 3]) -> (Mesh, Vec<f32>) {
    let mut m = Mesh::default(); let c = [0.115f32, 0.070, 0.045]; let mut leaf: Vec<f32> = Vec::new(); let mut r = Rng(4177);
    m.tube(&[(b + v3(0., -14., 0.), 21.), (b + v3(0., -2., 0.), 16.), (b + v3(0.5, 6., 0.), 11.), (b + v3(1., 18., 0.5), 8.6), (b + v3(0., 36., 1.), 8.0), (b + v3(-1., 56., 0.), 7.0), (b + v3(0.5, 78., -1.), 5.0), (b + v3(2., 100., 0.), 2.4)], 30, &c, 1.0);
    let mut limb = |m: &mut Mesh, y0: f32, e: V3, r0: f32| { let s = b + v3(0., y0, 0.); let mut p = Vec::new(); for i in 0..9 { let t = i as f32 / 8.; let q = s + (e - s) * t + v3(0., sin(PI * t) * -4., 0.); p.push((q, r0 * (1. - 0.72 * t))); } m.tube(&p, 12, &c, 0.7); };
    limb(&mut m, 44., nest + v3(0., -3.2, 0.), 4.6); limb(&mut m, 50., nest + v3(3., -2.2, 5.), 2.6);
    let mut add = |c: V3, s: f32, r: &mut Rng, leaf: &mut Vec<f32>| { let k = r.f(); let col = crown[if k < 0.60 { 0 } else if k < 0.88 { 1 } else { 2 }]; let col = v3(col[0], col[1], col[2]); let q = r.r(0.85, 1.15); if (c - nest).len() < 34. + s { return; } leaf.extend_from_slice(&[c.x, c.y, c.z, s, col.x * q, col.y * q, col.z * q, r.r(0., TAU)]); };
    for i in 0..9 { let a = i as f32 * 2.4 + 0.9; let (y0, l) = (46. + i as f32 * 5.2, 44. - i as f32 * 2.6); if cos(a - PI * 0.5) > 0.86 && i < 5 { continue; } let e = b + v3(cos(a) * l, y0 + 26. + r.r(0., 8.), sin(a) * l); limb(&mut m, y0, e, 3.4); for _ in 0..15 { let q = v3(r.n(), r.n() * 0.7, r.n()) * 9.; add(e + q + v3(0., 5., 0.), r.r(6., 10.5), &mut r, &mut leaf); } }
    for i in 0..120 { let a = i as f32 * 2.39996; let q = sqrt((i as f32 + 0.5) / 120.); let y = 104. + 26. * sqrt(1. - q * q * 0.96); let p = b + v3(cos(a) * q * 47., y - 10. * q, sin(a) * q * 47.); add(p, r.r(8., 13.), &mut r, &mut leaf); }
    (m, leaf)
}
pub fn nest() -> Mesh { let mut m = Mesh::default(); for i in 0..5 { let k = i as f32; m.torus(v3(0., k * 0.42 - 2.35, 0.), 3.9 + k * 0.32, 0.60, 40, 7, v3(0.30, 0.185, 0.085) * (0.8 + 0.12 * (i % 3) as f32), 0.7); } let mut r = Rng(771); for i in 0..190 { let a = r.r(0., TAU); let k = r.f(); let q = 3.6 + k * 1.9; let y = -2.3 + k * 1.95 + r.r(-0.1, 0.35); let l = r.r(0.9, 1.9); let da = l * 0.5 / q; let g = r.r(0.7, 1.35); let e = r.r(-0.3, 0.45); let p = |a: f32, y: f32, o: f32| v3(cos(a) * (q + o), y, sin(a) * (q + o)); m.tube(&[(p(a - da, y - e, r.r(0., 0.35)), 0.05), (p(a, y, 0.12), 0.07), (p(a + da, y + e, r.r(0., 0.4)), 0.035)], 4, &[0.42 * g, 0.27 * g, 0.12 * g], 0.); let _ = i; }
    for _ in 0..170 { let a = r.r(0., TAU); let q = sqrt(r.f()) * 4.9; let d = r.r(0., TAU); let l = r.r(0.5, 1.2); let c = v3(cos(a) * q, -0.60 + 0.024 * q * q, sin(a) * q); let g = r.r(0.75, 1.3); let e = v3(cos(d) * l, 0., sin(d) * l); m.tube(&[(c - e, 0.03), (c + v3(0., 0.05, 0.), 0.06), (c + e + v3(0., r.r(0., 0.12), 0.), 0.03)], 4, &[0.46 * g, 0.31 * g, 0.14 * g], 0.); }
    let b = (m.v.len() / 9) as u32; for i in 0..=6 { let q = i as f32 / 6. * 5.6; for j in 0..24 { let a = TAU * j as f32 / 24.; m.v.extend_from_slice(&[cos(a) * q, -0.62 + 0.024 * q * q, sin(a) * q, 0., 1., 0., 0.42, 0.29, 0.14]); } } m.strip(b, 6, 24); m }
/// 바람 고리 (z 방향을 보는 도넛)
pub fn ring() -> Mesh { let mut m = Mesh::default(); m.torus(v3(0., 0., 0.), 6., 0.24, 48, 8, v3(1., 0.78, 0.35), 0.0); for q in m.v.chunks_mut(9) { let (y, z) = (q[1], q[2]); q[1] = z; q[2] = y; let (y, z) = (q[4], q[5]); q[4] = z; q[5] = y; } m }
/// 야자나무
pub fn palm(lod: usize) -> Mesh { let mut m = Mesh::default(); let (nf, sg) = if lod == 0 { (11, 6) } else { (7, 3) }; let top = v3(1.5, 9.0, 0.2); let mut p = Vec::new(); let k = if lod == 0 { 6 } else { 3 }; for i in 0..=k { let t = i as f32 / k as f32; p.push((v3(1.5 * t * t, -1. + 10. * t, 0.2 * t), 0.46 - 0.20 * t)); } m.tube(&p, if lod == 0 { 7 } else { 4 }, &[1.5, 0.0], 0.15);
    for f in 0..nf { let a = f as f32 * 2.39996; let up = 0.95 - 0.95 * (f as f32 / nf as f32); let l = 4.6 + 0.7 * r1(f as i32, 1, 3); let b = (m.v.len() / 8) as u32; let d = v3(cos(a), 0., sin(a)); let s = v3(-sin(a), 0., cos(a)); for i in 0..=sg { let t = i as f32 / sg as f32; let c = top + d * (l * t * (1. - 0.12 * t)) + v3(0., 0.15 + up * 2.2 * t - (1.9 + up * 1.6) * t * t * 1.25, 0.); let w = 0.95 * pow(sin(PI * (0.10 + 0.88 * t)), 0.7) * if i % 2 == 1 { 1. } else { 0.72 }; let n = (v3(0., 1., 0.) + d * (0.5 * t)).nrm(); for q in [-1f32, 0., 1.] { let e = c + s * (w * q) - v3(0., abs(q) * 0.42 * (0.4 + t), 0.); let nn = (n + s * (q * 0.5)).nrm(); m.v.extend_from_slice(&[e.x, e.y, e.z, nn.x, nn.y, nn.z, 0.62 + 0.5 * t + 0.18 * (1. - abs(q)), 1.]); } }
        for i in 0..sg as u32 { for q in 0..2u32 { let a = b + i * 3 + q; m.t.extend_from_slice(&[a, a + 1, a + 3, a + 1, a + 4, a + 3]); } } }
    if lod == 0 { for i in 0..3 { let a = i as f32 * 2.1; m.blob(top + v3(cos(a) * 0.42, -0.42, sin(a) * 0.42), v3(0.34, 0.38, 0.34), 5, 7, 0., 0., (1.2, 2.0), 3); } } m }
/// 등대
pub fn lighthouse() -> Mesh { let mut m = Mesh::default(); let w = [0.86f32, 0.84, 0.78]; let r = [0.72f32, 0.09, 0.07]; m.tube(&[(v3(0., -8., 0.), 9.), (v3(0., 0.6, 0.), 8.4), (v3(0., 1.6, 0.), 7.6)], 20, &[0.42, 0.40, 0.37], 0.1); for i in 0..5 { let y = 1.4 + i as f32 * 8.; let q = |y: f32| 5.6 - y * 0.055; m.tube(&[(v3(0., y, 0.), q(y)), (v3(0., y + 8., 0.), q(y + 8.))], 24, if i % 2 == 0 { &w } else { &r }, 0.); }
    m.tube(&[(v3(0., 41., 0.), 3.4), (v3(0., 41.6, 0.), 5.2), (v3(0., 42.6, 0.), 5.2), (v3(0., 42.7, 0.), 2.8)], 24, &r, 0.); m.tube(&[(v3(0., 42.5, 0.), 2.7), (v3(0., 47., 0.), 2.7)], 16, &[2.6, 2.0, 0.9], 0.); m.tube(&[(v3(0., 47., 0.), 3.7), (v3(0., 47.4, 0.), 3.6), (v3(0., 50.4, 0.), 0.3), (v3(0., 52.5, 0.), 0.1)], 20, &r, 0.); m }
