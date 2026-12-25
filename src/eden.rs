//! 낙원 섬의 하루: 새 100종이 저마다의 방식으로 걷고, 쪼고, 헤엄치고, 날고, 존다. 임무도 끝도 없다
use crate::{flyer::*, island::*, math::*, species::SP, style};
use alloc::vec::Vec;
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Act { Rest = 0, Walk = 1, Peck = 2, Swim = 3, Fly = 4, Circle = 5, Hover = 6, Sleep = 7 }
pub const ACTS: [&str; 8] = ["쉬고 있어요", "산책하고 있어요", "맛있게 먹고 있어요", "헤엄치고 있어요", "날아가고 있어요", "하늘을 빙빙 돌아요", "꽃 사이를 날아요", "콜콜 자고 있어요"];
/// 떼의 수 (모이 떼 0~3, 물가 떼 4, 모래톱 떼 5)
const GR: usize = 6;
pub struct Res { pub f: Flyer, /** 새 번호. 100 부터는 내가 만든 새 */ pub sp: usize, n: u8, pub act: Act, t: f32, tg: V3, vel: V3, grp: usize, seat: V3, rad: f32, food: Option<u32>, chat: f32, wet: bool, tree: bool, tp: f32, slow: f32, air_t: f32 }
pub struct Feed { pub p: V3, pub id: u32, pub left: f32, pub wet: bool, n: usize, pub age: f32 }
pub struct Eden { pub b: Vec<Res>, pub feed: Vec<Feed>, trees: Vec<V3>, gc: [V3; GR], gt: [f32; GR], r: Rng, fid: u32, pub night: f32, pub half: bool, pub songs: Vec<(V3, f32, bool)> }
fn hyp(a: V3, b: V3) -> f32 { let (x, z) = (a.x - b.x, a.z - b.z); sqrt(x * x + z * z) }
fn surf(isl: &Island, x: f32, z: f32) -> f32 { isl.ground(x, z).max(isl.water(x, z)).max(0.) }
fn slope(isl: &Island, x: f32, z: f32) -> f32 { let e = 4.; abs(isl.ground(x + e, z) - isl.ground(x - e, z)).max(abs(isl.ground(x, z + e) - isl.ground(x, z - e))) / (2. * e) }
fn lake() -> V3 { v3(LAKEC.0, LAKE, LAKEC.1) }
impl Res { pub fn wet(&self) -> bool { self.wet } }
impl Eden {
    pub fn new(isl: &Island, guests: &[style::Recipe], seed: u32) -> Eden {
        let mut r = Rng(seed.wrapping_mul(2654435761) | 1); for _ in 0..9 { r.next(); }
        let top = { let m = crate::mesh::pompom(0); let mut b = v3(0., 0., 0.); for v in m.v.chunks(8) { if v[1] > b.y { b = v3(v[0], v[1], v[2]); } } b };
        let trees: Vec<V3> = isl.trees.iter().filter(|t| t.kind == 0 && hyp(t.p, lake()) < 480. && t.s0 > 0.).map(|t| { let (c, s) = (cos(t.rot), sin(t.rot)); t.p + v3(c * top.x - s * top.z, top.y - 0.12, s * top.x + c * top.z) * t.s0 }).collect();
        let mut e = Eden { b: Vec::new(), feed: Vec::new(), trees, gc: [V3::default(); GR], gt: [0.; GR], r, fid: 0, night: 0., half: false, songs: Vec::new() };
        for g in 0..GR { e.gc[g] = e.group_spot(isl, g); e.gt[g] = 12. + 9. * g as f32; }
        let mut list: Vec<(usize, u8, f32, [f32; 64])> = Vec::new(); for i in 0..guests.len() { list.push((SP.len() + i, if i % 2 == 0 { b'G' } else { b'T' }, 0.85, style::build(&guests[i]))); }
        let most = SP.iter().map(|s| s.c).max().unwrap_or(1); for k in 0..most { for (i, s) in SP.iter().enumerate() { if s.c > k { list.push((i, s.n, s.z * if k > 0 { 0.94 } else { 1. }, style::build(&s.r))); } } }
        for (i, (sp, n, sc, st)) in list.into_iter().enumerate() {
            let mut f = Flyer::new(st, 40 + i as u32); let sc = 0.34 + 0.76 * sc; f.sc = sc; f.yaw = e.r.f() * TAU; f.ph = e.r.f() * 6.; f.t = e.r.f() * 9.; let grp = match n { b'G' => sp % 4, b'S' => 4, b'P' => 5, _ => 0 };
            let mut q = Res { f, sp, n, act: Act::Rest, t: e.r.r(0., 6.), tg: V3::default(), vel: V3::default(), grp, seat: V3::default(), rad: e.r.r(60., 210.), food: None, chat: e.r.r(0., 9.), wet: false, tree: false, tp: 0., slow: 0., air_t: 0. };
            let (p, w, t) = e.spot(isl, &q, 1e9); q.f.pos = p; q.wet = w; q.tree = t; q.seat = p; if n == b'A' { q.act = Act::Circle; q.seat = v3(e.r.r(-150., 150.), e.r.r(38., 100.), e.r.r(-110., 170.)); q.t = e.r.r(20., 70.); let a = e.r.f() * TAU; q.f.pos = v3(q.seat.x + cos(a) * q.rad, 14. + q.seat.y, q.seat.z + sin(a) * q.rad); q.f.air.t = 1.; q.f.air.x = 1.; q.f.amp.t = 0.3; } if n == b'H' { q.act = Act::Hover; q.f.air.x = 1.; q.tg = p; }
            e.b.push(q);
        } e
    }
    fn group_spot(&mut self, isl: &Island, g: usize) -> V3 {
        for k in 0..900 { let (x, z) = if g == 5 { (self.r.r(-300., 260.), self.r.r(430., 780.)) } else if g == 4 { let a = self.r.f() * TAU; (LAKEC.0 + cos(a) * self.r.r(120., 260.), LAKEC.1 + sin(a) * self.r.r(100., 230.)) } else { let a = self.r.f() * TAU; let q = self.r.r(200., 330.); (LAKEC.0 + cos(a) * q, LAKEC.1 + sin(a) * q * 0.9) };
            let h = isl.ground(x, z); let w = isl.water(x, z); let good = match g { 5 => h > 1.6 && h < 5.5 && w < h, 4 => abs(h - LAKE) < 0.7, _ => h > 15.2 && h < 34. && w < h }; if good && (slope(isl, x, z) < 0.22 || k > 700) && (g > 3 || !self.trees.iter().any(|t| { let (a, b) = (t.x - x, t.z - z); a * a + b * b < 150. })) { return v3(x, h, z); } }
        lake() + v3(0., 3., -235.)
    }
    /// 이 새가 머물 만한 자리: (몸 가운데 자리, 물 위인지, 나무 위인지). near 는 지금 자리에서 얼마나 가까이
    fn spot(&mut self, isl: &Island, q: &Res, near: f32) -> (V3, bool, bool) {
        let sc = q.f.sc; let from = q.f.pos; let hi = 0.9 * sc; let night = self.night > 0.5;
        if matches!(q.n, b'T' | b'O') || night && matches!(q.n, b'A' | b'H') { let n = self.trees.len(); if n > 0 { let mut best = None; for _ in 0..60 { let t = self.trees[self.r.next() as usize % n]; let top = t + v3(0., 0.72 * sc, 0.); if hyp(t, from) < near && !self.b.iter().any(|b| hyp(b.f.pos, t) < 2.5 || hyp(b.tg, t) < 2.5) { return (top, false, true); } if best.is_none() { best = Some(top); } } if near > 1e8 { return (best.unwrap(), false, true); } return (from, q.wet, q.tree); } }
        let c = match q.n { b'G' | b'S' | b'P' => self.gc[q.grp], _ => from };
        for k in 0..400 { let wide = 1. + k as f32 / 100.; let a = self.r.f() * TAU; let m = sqrt(self.r.f());
            let (x, z) = match q.n { b'G' => (c.x + cos(a) * m * 7. * wide, c.z + sin(a) * m * 7. * wide), b'S' => if q.sp % 3 == 0 { let l = lake(); (l.x + cos(a) * self.r.r(110., 260.), l.z + sin(a) * self.r.r(90., 235.)) } else { (c.x + cos(a) * m * 26. * wide, c.z + sin(a) * m * 26. * wide) }, b'P' => (c.x + cos(a) * m * 11. * wide, c.z + sin(a) * m * 11. * wide), b'W' => { let l = lake(); (l.x + cos(a) * m * 200., l.z + sin(a) * m * 180.) } b'H' => (FLOW.0 + cos(a) * m * FLOW.2 * 0.8, FLOW.1 + sin(a) * m * FLOW.2 * 0.8), _ => { let l = lake(); let d = self.r.r(195., 350.); (l.x + cos(a) * d, l.z + sin(a) * d) } };
            let p = v3(x, 0., z); if near < 1e8 && k < 300 && hyp(p, from) > near { continue; } let h = isl.ground(x, z); let w = isl.water(x, z);
            match q.n { b'W' => { if w > h + 0.8 && w > 10. { return (v3(x, w + self.float(q), z), true, false); } } b'H' => { if h > 12. { return (v3(x, h + self.r.r(1.3, 2.8), z), false, false); } }
                b'S' => { if h > LAKE - 0.55 - q.f.st[48] * 0.35 && h < LAKE + 0.9 { return (v3(x, h + hi, z), false, false); } } b'P' => { if h > 1.0 && h < 6. && w < h { return (v3(x, h + hi, z), false, false); } }
                _ => { if h > 14.8 && h < 45. && w < h && slope(isl, x, z) < 0.3 && !self.trees.iter().any(|t| { let (a, b) = (t.x - x, t.z - z); a * a + b * b < 16. }) { return (v3(x, h + hi, z), false, false); } } } }
        (if near > 1e8 { lake() + v3(cos(sc * 40.) * 30., 2., sin(sc * 40.) * 30.) } else { from }, q.wet, q.tree)
    }
    /// 물에 떴을 때 몸 가운데의 높이
    fn float(&self, q: &Res) -> f32 { q.f.sc * (0.46 - q.f.st[48]) }
    /// 땅이나 물 위에서 몸 가운데의 높이
    fn stand(isl: &Island, q: &Res, p: V3) -> f32 { let g = isl.ground(p.x, p.z); let w = isl.water(p.x, p.z); if q.wet && w > g + 0.3 * q.f.sc { w + q.f.sc * (0.46 - q.f.st[48]) } else if w > g { (g + 0.9 * q.f.sc).max(w + q.f.sc * (0.45 - q.f.st[48])) } else { g + 0.9 * q.f.sc } }
    /// 모이 뿌리기. 가까이 있는 새들이 모여든다
    pub fn scatter(&mut self, isl: &Island, p: V3) -> usize {
        let wet = isl.water(p.x, p.z) > isl.ground(p.x, p.z) + 0.5; self.fid += 1; let id = self.fid; if self.feed.len() > 2 { self.feed.remove(0); } let night = self.night > 0.6;
        let mut c: Vec<(f32, usize)> = self.b.iter().enumerate().filter(|(i, q)| !(self.half && i % 2 == 1) && q.food.is_none() && q.act != Act::Fly && !(night && q.n != b'O') && if wet { q.n == b'W' || q.sp == 33 } else { !matches!(q.n, b'H' | b'W') && (q.n != b'A' || i % 3 == 0) || q.n == b'W' && hyp(q.f.pos, p) < 60. }).map(|(i, q)| (hyp(q.f.pos, p) + abs(q.f.pos.y - p.y) * 0.6, i)).filter(|q| q.0 < 260.).collect(); c.sort_unstable_by(|a, b| a.0.partial_cmp(&b.0).unwrap()); c.truncate(14); let n = c.len();
        for (k, (d, i)) in c.into_iter().enumerate() { let a = k as f32 * 2.39996 + p.x; let m = 1.15 + 0.95 * sqrt(k as f32); let (x, z) = (p.x + cos(a) * m, p.z + sin(a) * m); let j = self.r.r(0., 1.2) + d * 0.004; let q = &mut self.b[i]; q.food = Some(id); q.wet = wet && q.n == b'W' || isl.water(x, z) > isl.ground(x, z) + 0.6; q.tree = false; q.tg = v3(x, 0., z); let y = Self::stand(isl, q, q.tg); q.tg.y = y; q.act = Act::Rest; q.t = j; q.f.happy = 0.6; }
        self.feed.push(Feed { p: v3(p.x, surf(isl, p.x, p.z), p.z), id, left: 1., wet, n, age: 0. }); n
    }
    fn start(q: &mut Res) { let d = hyp(q.tg, q.f.pos); let up = abs(q.tg.y - q.f.pos.y); let far = if q.f.sc > 1.2 { 26. } else { 13. }; let swim = q.n == b'W' && q.wet && up < 1.5 && d < 48. && q.food.is_none(); q.act = if (d > far || up > 3.5) && !swim { Act::Fly } else if q.wet { Act::Swim } else { Act::Walk }; q.air_t = 0.; q.slow = 0.; if q.act == Act::Fly { q.vel = v3(0., 4., 0.); } }
    /// 하던 일이 끝나면 다음 할 일을 고른다
    fn next(&mut self, isl: &Island, i: usize) {
        let mut q = core::mem::replace(&mut self.b[i], Res { f: Flyer::new([1.; 64], 1), sp: 0, n: 0, act: Act::Rest, t: 0., tg: V3::default(), vel: V3::default(), grp: 0, seat: V3::default(), rad: 0., food: None, chat: 0., wet: false, tree: false, tp: 0., slow: 0., air_t: 0. });
        let u = self.r.f(); let day = self.night < 0.5; let mv = |e: &mut Eden, q: &mut Res, near: f32| { let (p, w, t) = e.spot(isl, q, near); q.tg = p; q.wet = w; q.tree = t; Self::start(q); };
        if let Some(id) = q.food { if self.feed.iter().any(|f| f.id == id) { if hyp(q.tg, q.f.pos) > 0.7 { Self::start(&mut q); } else { q.act = Act::Peck; q.t = 1.4 + u * 1.6; } self.b[i] = q; return; } q.food = None; if !matches!(q.n, b'W' | b'G') || q.n == b'G' && hyp(q.f.pos, self.gc[q.grp]) > 25. { mv(self, &mut q, 1e9 - 1e3); self.b[i] = q; return; } if q.n == b'W' && !(isl.water(q.f.pos.x, q.f.pos.z) > isl.ground(q.f.pos.x, q.f.pos.z) + 0.8) { mv(self, &mut q, 1e8 - 1.); self.b[i] = q; return; } }
        let sleeper = if q.n == b'O' { day } else { !day };
        if sleeper { let ok = match q.n { b'T' | b'O' | b'A' | b'H' => q.tree, _ => true }; if ok { q.act = Act::Sleep; q.t = 4. + u * 4.; } else { mv(self, &mut q, 9e7); } self.b[i] = q; return; }
        match q.n {
            b'A' | b'O' => { if q.act == Act::Circle && u < 0.35 || q.act != Act::Circle && u < 0.30 && !q.tree { let n = self.trees.len().max(1); if let Some(t) = self.trees.get(self.r.next() as usize % n) { q.tg = *t + v3(0., 0.72 * q.f.sc, 0.); q.tree = true; q.wet = false; Self::start(&mut q); } } else { if q.act != Act::Circle { q.seat = v3(self.r.r(-150., 150.), self.r.r(38., 100.), self.r.r(-110., 170.)); q.rad = self.r.r(60., 200.); } q.act = Act::Circle; q.tree = false; q.t = self.r.r(25., 70.); } }
            b'H' => { q.act = Act::Hover; q.tree = false; let (p, _, _) = self.spot(isl, &q, 28.); q.tg = p; q.t = 1.2 + 2.2 * u; }
            b'W' => { if u < 0.42 { q.act = Act::Rest; q.t = 2. + self.r.f() * 5.; } else if u < 0.60 { q.act = Act::Peck; q.t = 1.5 + self.r.f() * 2.; } else { let near = if u > 0.95 { 1e7 } else { 34. }; mv(self, &mut q, near); } }
            b'T' => { if u < 0.50 { q.act = Act::Rest; q.t = 5. + self.r.f() * 10.; if u < 0.2 { q.f.jump(3.); } } else if u < 0.80 || !q.tree { mv(self, &mut q, 170.); if q.act != Act::Fly { q.act = Act::Rest; q.t = 4.; } } else { let l = lake(); let n = q.n; q.n = b'M'; let s = q.f.pos; mv(self, &mut q, 90.); q.n = n; if hyp(q.tg, s) < 1. || hyp(q.tg, l) < 100. { q.act = Act::Rest; q.t = 3.; } } }
            _ => { let c = self.gc[q.grp]; let far = (matches!(q.n, b'G' | b'P') || q.n == b'S' && q.sp % 3 != 0) && hyp(q.f.pos, c) > if q.n == b'S' { 60. } else { 24. }; let still = if q.n == b'S' { 0.35 } else { 0.18 }; if far { mv(self, &mut q, 1e7); if q.act != Act::Fly { q.act = Act::Fly; q.air_t = 0.; } } else if u < still { q.act = Act::Rest; q.t = 1.5 + self.r.f() * if q.n == b'S' { 7. } else { 3. }; } else if u < 0.55 { q.act = Act::Peck; q.t = 1.2 + self.r.f() * 2.6; } else { let near = if q.n == b'M' { 38. } else { 16. }; mv(self, &mut q, near); if q.act == Act::Fly && hyp(q.tg, q.f.pos) < near + 4. { q.act = Act::Walk; } } }
        }
        self.b[i] = q;
    }
    pub fn off(&self, i: usize) -> bool { self.half && i % 2 == 1 && self.b[i].sp < SP.len() }
    pub fn step(&mut self, dt: f32, isl: &Island, me: V3, ear: V3, night: f32) {
        self.night = night; let day = night < 0.5; for g in 0..GR { self.gt[g] -= dt; if self.gt[g] < 0. { self.gt[g] = self.r.r(45., 95.); if day { self.gc[g] = self.group_spot(isl, g); } } }
        for f in self.feed.iter_mut() { f.age += dt; } { let b = &self.b; self.feed.retain(|f| f.left > 0. && f.age < 75. && (f.n > 0 || f.age < 14.) && (f.age < 40. || b.iter().any(|q| q.food == Some(f.id)))); }
        for i in 0..self.b.len() {
            if self.off(i) { continue; } let wake = { let q = &self.b[i]; q.act == Act::Sleep && (if q.n == b'O' { !day } else { day }) && self.r.f() < dt * 0.12 }; let bed = { let q = &self.b[i]; q.act != Act::Sleep && q.act != Act::Fly && (if q.n == b'O' { day } else { !day }) && self.r.f() < dt * 0.10 };
            let q = &mut self.b[i]; q.t -= dt; q.chat -= dt; let sc = q.f.sc; let mut done = wake || bed; if bed { q.food = None; } q.tp = 0.; let mut roll = 0.;
            match q.act {
                Act::Rest | Act::Peck | Act::Sleep => { let y = if q.tree { q.f.pos.y } else { Self::stand(isl, q, q.f.pos) }; q.f.pos.y += (y - q.f.pos.y) * (dt * 6.).min(1.); q.f.air.t = 0.; q.f.amp.t = 0.;
                    if q.wet { q.f.pos.y += sin(q.f.t * 1.5) * 0.002; roll = 0.04 * sin(q.f.t * 1.1); }
                    if q.act == Act::Sleep { q.f.happy = q.f.happy.max(0.45); q.tp = -0.10; } else if q.act == Act::Peck { let s = sin(q.f.t * if q.wet { 2.2 } else { 6.5 - 1.6 * sc }); q.tp = if s > -0.2 { -0.95 } else { -0.1 }; if let Some(id) = q.food { if let Some(f) = self.feed.iter_mut().find(|f| f.id == id) { f.left -= dt * 0.006; q.f.yaw += adiff(atan2(f.p.x - q.f.pos.x, f.p.z - q.f.pos.z), q.f.yaw) * dt * 4.; } } }
                    else { q.f.yaw += 0.5 * sin(q.f.t * 0.7 + i as f32) * dt; let d = me - q.f.pos; if d.dot(d) < 90. { q.f.yaw += adiff(atan2(d.x, d.z), q.f.yaw) * dt * 3.; if q.chat < 0. { q.chat = 6.; q.f.jump(3.4); q.f.happy = 1.; self.songs.push((q.f.pos, sc, false)); } } }
                    if q.t < 0. { done = true; } }
                Act::Walk | Act::Swim => { let d = v3(q.tg.x - q.f.pos.x, 0., q.tg.z - q.f.pos.z); let l = d.len(); q.f.air.t = 0.; q.f.amp.t = 0.; q.slow += dt; if l < 0.35 || q.slow > 40. { q.t = 0.; done = true; q.tg = q.f.pos; } else { let ty = atan2(d.x, d.z); let e = adiff(ty, q.f.yaw); q.f.yaw += e * (dt * 4.).min(1.); let v = if q.act == Act::Swim { 1.5 } else { 1.3 + 1.0 * sc } * if q.food.is_some() { 1.9 } else { 1. } * clamp(1.2 - abs(e), 0.05, 1.); let s = (v * dt).min(l); q.f.pos.x += d.x / l * s; q.f.pos.z += d.z / l * s;
                        if q.act == Act::Walk { if sc < 0.8 { if q.f.hop <= 0. { q.f.jump(2.3); } } else { roll = 0.13 * sin(q.f.t * 8.5 / sc); q.tp = 0.05 * sin(q.f.t * 17. / sc); } } else { roll = 0.05 * sin(q.f.t * 1.7); } }
                    let y = Self::stand(isl, q, q.f.pos); q.f.pos.y += (y - q.f.pos.y) * (dt * 9.).min(1.); if q.act == Act::Swim && isl.ground(q.f.pos.x, q.f.pos.z) > isl.water(q.f.pos.x, q.f.pos.z) - 0.4 && q.food.is_none() { let c = lake(); q.tg = v3(lerp(q.f.pos.x, c.x, 0.3), 0., lerp(q.f.pos.z, c.z, 0.3)); } }
                Act::Fly => { q.air_t += dt; let d = q.tg - q.f.pos; let hd = sqrt(d.x * d.x + d.z * d.z); q.f.air.t = 1.; q.f.effort = 0.35 + 0.5 * ss(-sc, -1.1, -0.5); let up = q.vel.y > 1.; q.f.amp.t = if up || hd < 14. { 1. } else if sin(q.f.t * 0.9) > 0.35 { 0.25 } else { 0.8 };
                    let g = surf(isl, q.f.pos.x, q.f.pos.z).max(surf(isl, q.f.pos.x + q.vel.x, q.f.pos.z + q.vel.z)); let alt = if hd > 34. { (g + 15. + 8. * sin(i as f32)).max(q.tg.y + 4.) } else { q.tg.y + hd * 0.42 }; let sp = (hd * 0.75).max(1.4).min(13. + 4. * sc); let w = v3(d.x / hd.max(0.01) * sp, clamp((alt - q.f.pos.y) * 1.5, -9., 8.), d.z / hd.max(0.01) * sp); let k = if hd < 14. { 7. } else { 1.9 }; q.vel = q.vel + (w - q.vel) * (dt * k).min(1.); q.f.pos = q.f.pos + q.vel * dt; let lo = surf(isl, q.f.pos.x, q.f.pos.z) + 0.6 * sc; if q.f.pos.y < lo { q.f.pos.y = lo; }
                    let hv = sqrt(q.vel.x * q.vel.x + q.vel.z * q.vel.z); if hv > 0.8 { let e = adiff(atan2(q.vel.x, q.vel.z), q.f.yaw); q.f.yaw += e * (dt * 5.).min(1.); roll = clamp(-e * 1.5, -0.7, 0.7); } q.tp = clamp(atan2(q.vel.y, hv.max(3.)), -0.5, 0.7); if hd < 1.0 && abs(q.f.pos.y - q.tg.y) < 0.6 || q.air_t > 60. { q.f.pos = q.tg; q.f.sq.v -= 3.; q.f.air.t = 0.; q.act = Act::Rest; q.t = 0.4 + 0.8 * sc; q.vel = V3::default(); } }
                Act::Circle => { q.f.air.t = 1.; q.f.effort = 0.15; let glide = sin(q.f.t * 0.5 + i as f32) > -0.4; q.f.amp.t = if glide { 0.05 } else { 0.7 }; let (dx, dz) = (q.f.pos.x - q.seat.x, q.f.pos.z - q.seat.z); let a = atan2(dz, dx); let dir = if i % 2 == 0 { 1. } else { -1. }; let r0 = sqrt(dx * dx + dz * dz); let sp = 9. + 3.5 * sc; let head = a + dir * (PI * 0.5 - clamp((q.rad - r0) / 40., -0.9, 0.9)); let ty = atan2(cos(head), sin(head)); let e = adiff(ty, q.f.yaw); q.f.yaw += clamp(e, -0.9, 0.9) * (dt * 1.6).min(1.); roll = clamp(-e * 1.2, -0.6, 0.6) - 0.22 * dir * -1.; let ay = (LAKE + q.seat.y + 6. * sin(q.f.t * 0.16)).max(surf(isl, q.f.pos.x, q.f.pos.z) + 22.); q.vel = v3(sin(q.f.yaw) * sp, clamp((ay - q.f.pos.y) * 0.5, -3., 4.), cos(q.f.yaw) * sp); q.f.pos = q.f.pos + q.vel * dt; q.tp = clamp(q.vel.y * 0.06, -0.2, 0.25); if q.t < 0. { done = true; } }
                Act::Hover => { q.f.air.t = 1.; q.f.amp.t = 1.; q.f.effort = 3.2; let d = q.tg - q.f.pos; let l = d.len(); let sp = (l * 3.).min(11.); q.f.pos = q.f.pos + d * (sp * dt / l.max(0.05)).min(1.); q.f.pos.y += sin(q.f.t * 5.) * 0.004; if l > 1.2 { let e = adiff(atan2(d.x, d.z), q.f.yaw); q.f.yaw += e * (dt * 7.).min(1.); roll = clamp(-e, -0.5, 0.5); q.tp = -0.12; } else { q.tp = -0.25; } if q.t < 0. { done = true; } }
            }
            let f = &mut q.f; f.pitch += (q.tp - f.pitch) * (dt * if q.act == Act::Peck { 11. } else { 4.5 }).min(1.); f.roll += (roll - f.roll) * (dt * 5.).min(1.); if f.step(dt) && false {} let near = { let d = ear - f.pos; d.dot(d) < 4900. }; if near && q.act != Act::Sleep && self.r.f() < dt * 0.030 { self.songs.push((q.f.pos, q.f.sc, q.n == b'O')); q.f.gape = 1.; }
            if done { self.next(isl, i); }
        }
        // 서로 겹치지 않게 살짝 밀어 준다
        let n = self.b.len(); for i in 0..n { if !Self::low(&self.b[i]) || self.off(i) { continue; } for j in i + 1..n { if !Self::low(&self.b[j]) || self.off(j) { continue; } let (a, b) = (self.b[i].f.pos, self.b[j].f.pos); let (dx, dz) = (b.x - a.x, b.z - a.z); let m = (self.b[i].f.sc + self.b[j].f.sc) * 0.98; let d2 = dx * dx + dz * dz; if d2 < m * m && abs(a.y - b.y) < 3. { let d = sqrt(d2).max(0.02); let k = (m - d) * (dt * 3.).min(0.5) / d; let p = &mut self.b[i].f.pos; p.x -= dx * k; p.z -= dz * k; let p = &mut self.b[j].f.pos; p.x += dx * k; p.z += dz * k; } } }
    }
    fn low(q: &Res) -> bool { !q.tree && !matches!(q.act, Act::Fly | Act::Circle | Act::Hover) }
    /// 구경할 새 고르기: 자는 새보다 움직이는 새를, 같은 새를 잇달아 보지 않게
    pub fn pick(&mut self, last: Option<usize>) -> usize { let n = self.b.len(); let mut i = 0; for k in 0..60 { i = self.r.next() as usize % n; if Some(i) == last || self.off(i) || last.map_or(false, |l| self.b[l].sp == self.b[i].sp) { continue; } if self.b[i].act == Act::Sleep && k < 40 { continue; } break; } i }
}
