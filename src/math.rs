//! 기본 수학: 벡터, 행렬, 난수, 용수철
pub use core::f32::consts::PI;
pub const TAU: f32 = 2.0 * PI;
pub fn sin(x: f32) -> f32 { libm::sinf(x) }
pub fn cos(x: f32) -> f32 { libm::cosf(x) }
pub fn exp(x: f32) -> f32 { libm::expf(x) }
pub fn pow(x: f32, y: f32) -> f32 { libm::powf(x, y) }
pub fn sqrt(x: f32) -> f32 { libm::sqrtf(x) }
pub fn atan2(y: f32, x: f32) -> f32 { libm::atan2f(y, x) }
pub fn abs(x: f32) -> f32 { if x < 0.0 { -x } else { x } }
pub fn floor(x: f32) -> f32 { libm::floorf(x) }
pub fn clamp(x: f32, a: f32, b: f32) -> f32 { if x < a { a } else if x > b { b } else { x } }
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn sgn(x: f32) -> f32 { if x < 0.0 { -1.0 } else { 1.0 } }
pub fn ss(x: f32, a: f32, b: f32) -> f32 { let t = clamp((x - a) / (b - a), 0.0, 1.0); t * t * (3.0 - 2.0 * t) }
pub fn gauss(x: f32, w: f32) -> f32 { exp(-(x / w) * (x / w)) }
/// 털 무늬용 빠른 사인
pub fn fsin(x: f32) -> f32 { let t = x * (1.0 / TAU); let t = t - floor(t) - 0.5; let y = 16.0 * t * (abs(t) - 0.5); y * (0.775 + 0.225 * abs(y)) }

#[derive(Clone, Copy, Default, Debug)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
pub const fn v3(x: f32, y: f32, z: f32) -> V3 { V3 { x, y, z } }
impl core::ops::Add for V3 { type Output = V3; fn add(self, o: V3) -> V3 { v3(self.x + o.x, self.y + o.y, self.z + o.z) } }
impl core::ops::Sub for V3 { type Output = V3; fn sub(self, o: V3) -> V3 { v3(self.x - o.x, self.y - o.y, self.z - o.z) } }
impl core::ops::Mul<f32> for V3 { type Output = V3; fn mul(self, s: f32) -> V3 { v3(self.x * s, self.y * s, self.z * s) } }
impl V3 {
    pub fn dot(self, o: V3) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn cross(self, o: V3) -> V3 { v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x) }
    pub fn len(self) -> f32 { sqrt(self.dot(self)) }
    pub fn nrm(self) -> V3 { let l = self.len(); if l < 1e-9 { self } else { self * (1.0 / l) } }
}
#[derive(Clone, Copy)]
pub struct M3(pub [f32; 9]);
impl M3 {
    pub fn diag(a: f32, b: f32, c: f32) -> M3 { M3([a, 0., 0., 0., b, 0., 0., 0., c]) }
    pub fn rx(a: f32) -> M3 { let (c, s) = (cos(a), sin(a)); M3([1., 0., 0., 0., c, -s, 0., s, c]) }
    pub fn ry(a: f32) -> M3 { let (c, s) = (cos(a), sin(a)); M3([c, 0., s, 0., 1., 0., -s, 0., c]) }
    pub fn rz(a: f32) -> M3 { let (c, s) = (cos(a), sin(a)); M3([c, -s, 0., s, c, 0., 0., 0., 1.]) }
    pub fn v(&self, p: V3) -> V3 { let m = &self.0; v3(m[0] * p.x + m[1] * p.y + m[2] * p.z, m[3] * p.x + m[4] * p.y + m[5] * p.z, m[6] * p.x + m[7] * p.y + m[8] * p.z) }
}
impl core::ops::Mul for M3 { type Output = M3; fn mul(self, o: M3) -> M3 { let mut r = [0.0; 9]; for i in 0..3 { for j in 0..3 { for k in 0..3 { r[i * 3 + j] += self.0[i * 3 + k] * o.0[k * 3 + j]; } } } M3(r) } }

pub struct Rng(pub u32);
impl Rng {
    pub fn next(&mut self) -> u32 { let mut x = self.0; x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.0 = x; x }
    pub fn f(&mut self) -> f32 { (self.next() >> 8) as f32 / 16777216.0 }
    pub fn r(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    pub fn n(&mut self) -> f32 { let mut s = 0.0; for _ in 0..6 { s += self.f(); } (s - 3.0) * 1.414 }
}
/// 감쇠 용수철: 말랑말랑한 움직임은 모두 이것으로 만든다
#[derive(Clone, Copy)]
pub struct Spring { pub x: f32, pub v: f32, pub t: f32, pub k: f32, pub c: f32 }
impl Spring {
    pub const fn new(x: f32, k: f32, c: f32) -> Spring { Spring { x, v: 0.0, t: x, k, c } }
    pub fn step(&mut self, dt: f32) { self.v += (self.k * (self.t - self.x) - self.c * self.v) * dt; self.x += self.v * dt; }
}
