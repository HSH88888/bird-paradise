//! 새들의 낙원 - 인형 새가 네 계절 섬을 날아다니는 모험 (외부 게임 엔진 없이 Rust 로만)
#![no_std]
#![allow(static_mut_refs)]
extern crate alloc;
mod eden; mod flyer; mod game; mod gl; mod island; mod isle; mod math; mod mesh; mod model; mod shaders; mod sound; mod species; mod style;
use alloc::{string::String, vec, vec::Vec};
use game::*; use island::*; use math::*; use model::*;

// 작은 메모리 관리자: 2의 거듭제곱 크기별로 빈칸을 재사용한다
struct Alloc; static mut FREE: [usize; 32] = [0; 32]; static mut TOP: usize = 0;
extern "C" { static __heap_base: u8; }
unsafe impl core::alloc::GlobalAlloc for Alloc {
    unsafe fn alloc(&self, l: core::alloc::Layout) -> *mut u8 {
        let c = (usize::BITS - (l.size().max(16) - 1).leading_zeros()) as usize; let f = &raw mut FREE; let h = (*f)[c]; if h != 0 { (*f)[c] = *(h as *const usize); return h as *mut u8; }
        if TOP == 0 { TOP = (&raw const __heap_base as usize + 15) & !15; } let p = TOP; TOP += 1 << c; let need = (TOP + 65535) >> 16; let have = core::arch::wasm32::memory_size(0); if need > have && core::arch::wasm32::memory_grow(0, need - have) == usize::MAX { return core::ptr::null_mut(); } p as *mut u8
    }
    unsafe fn dealloc(&self, p: *mut u8, l: core::alloc::Layout) { let c = (usize::BITS - (l.size().max(16) - 1).leading_zeros()) as usize; let f = &raw mut FREE; *(p as *mut usize) = (*f)[c]; (*f)[c] = p as usize; }
}
#[global_allocator] static A: Alloc = Alloc;
#[panic_handler] fn panic(_: &core::panic::PanicInfo) -> ! { core::arch::wasm32::unreachable() }

/// 그래픽카드에 올린 새 한 종류
struct Skin { nt: i32, nf: f32, m: Model, vm: i32, vf: i32, mb: i32, ib: i32, fb: i32 }
impl Skin {
    fn new(st: &[f32; 64], dens: f32) -> Skin { unsafe { model::ST = *st; } let m = build(dens); let mb = gl::vbuf(&m.verts); let ib = gl::ibuf(&m.tris); let fb = gl::vbuf(&m.fur); let vm = gl::vao(); unsafe { for i in 0..4 { gl::g_attr(mb, i, 3, 48, i * 12, 0); } gl::g_ibo(ib); } let vf = gl::vao(); unsafe { for i in 0..4 { gl::g_attr(fb, i, 3, 52, i * 12, 1); } gl::g_attr(fb, 4, 1, 52, 48, 1); } let mut s = Skin { nt: 0, nf: 0., m, vm, vf, mb, ib, fb }; s.trim(); s }
    /// 그래픽카드에 올린 뒤에는 메모리에서 비운다
    fn trim(&mut self) { self.nt = self.m.tris.len() as i32; self.nf = (self.m.fur.len() / FS) as f32; self.m.tris = Vec::new(); self.m.fur = Vec::new(); self.m.verts = Vec::new(); }
    fn re(&mut self, st: &[f32; 64], dens: f32) { unsafe { model::ST = *st; } self.m = build(dens); gl::vre(self.mb, &self.m.verts); gl::ire(self.ib, &self.m.tris); gl::vre(self.fb, &self.m.fur); self.trim(); }
}
struct Shape { vao: i32, n: i32, vb: i32 }
fn tree_shape(m: &mesh::Mesh) -> Shape { let b = gl::vbuf(&m.v); let i = gl::ibuf(&m.t); let vao = gl::vao(); unsafe { gl::g_attr(b, 0, 3, 32, 0, 0); gl::g_attr(b, 1, 3, 32, 12, 0); gl::g_attr(b, 2, 2, 32, 24, 0); gl::g_ibo(i); } Shape { vao, n: m.t.len() as i32, vb: b } }
fn prop_shape(m: &mesh::Mesh) -> Shape { let b = gl::vbuf(&m.v); let i = gl::ibuf(&m.t); let vao = gl::vao(); unsafe { for k in 0..3 { gl::g_attr(b, k, 3, 36, k * 12, 0); } gl::g_ibo(i); } Shape { vao, n: m.t.len() as i32, vb: b } }
const CH: usize = 16;
/// 한 번에 그릴 수 있는 낙원 섬 새의 수
const ZV: usize = 90;
struct Chunk { c: V3, r: f32, wet: bool }
struct TBin { c: V3, r: f32, a: u32, m: u32, b: u32 }
struct App {
    /// 낙원 섬의 새들: 종마다 하나씩, 털은 적게
    zoo: Vec<Skin>, guests: Vec<style::Recipe>, zt: i32, opt: (bool, usize),
    isl: Island, kind: usize, once: bool, plain: i32, light: Shape, lightp: Option<V3>, g: Option<Game>, rec: style::Recipe, stage: usize, skins: Vec<Skin>, pr: Vec<i32>, ve: i32, tt: i32, sh: i32, nt: i32, th: i32, tc: i32, tn: i32, grid: Vec<Shape>, cbuf: i32, chunks: Vec<Chunk>, bins: Vec<TBin>, tbuf: i32, tsh: Vec<Shape>, imp: i32, leafb: i32, leafn: i32, grass: i32, trunk: Shape, nestm: Shape, ringm: Shape, cloud: i32, ncl: i32, partb: i32, partv: i32,
    w: f32, h: f32, dpr: f32, res: f32, shown: f32, avg: f32, slow: f32, q: usize, tab: Vec<f32>, hud: [f32; 64], seed: u32, save: [f32; 8], map: Vec<u8>, dirty: f32, rough: bool, 
}
static mut APP: Option<App> = None;
fn app() -> &'static mut App { unsafe { APP.as_mut().unwrap() } }
fn game() -> &'static mut Game { app().g.as_mut().unwrap() }

#[no_mangle] pub extern "C" fn start() {
    use shaders::*; let sh = |v: &str, f: &str, bird: bool| { let mut a = String::from(HEAD).replace("gl_FRAG", "vec2(0.)"); if bird { a.push_str(DEFORM); } a.push_str(v); let mut b = String::from(HEAD).replace("gl_FRAG", "gl_FragCoord.xy"); b.push_str(f); gl::prog(&a, &b) };
    let pr = vec![sh(SHADOW_V, SHADOW_F, true), sh(MESH_V, MESH_F, true), sh(FUR_V, FUR_F, true), sh(FULL_V, SKY_F, false), sh(TER_V, TER_F, false), sh(WAT_V, WAT_F, false), sh(TREE_V, TREE_F, false), sh(IMP_V, IMP_F, false), sh(GRASS_V, FUR_F, false), sh(PROP_V, PROP_F, false), sh(CLOUD_V, CLOUD_F, false), sh(BEAM_V, BEAM_F, false), sh(PART_V, PART_F, false)];
    let z = || Shape { vao: 0, n: 0, vb: 0 }; unsafe { APP = Some(App { zoo: Vec::new(), guests: Vec::new(), zt: 0, opt: (false, 0), isl: Island::new(0), kind: 0, once: false, plain: 0, light: z(), lightp: None, g: None, rec: style::DEF, stage: 0, skins: Vec::new(), pr, ve: gl::vao(), tt: gl::g_ftex(3, (NP * NF) as i32), sh: gl::g_shadow(1024), nt: 0, th: 0, tc: 0, tn: 0, grid: Vec::new(), cbuf: 0, chunks: Vec::new(), bins: Vec::new(), tbuf: 0, tsh: Vec::new(), imp: 0, leafb: 0, leafn: 0, grass: 0, trunk: z(), nestm: z(), ringm: z(), cloud: 0, ncl: 0, partb: 0, partv: 0, w: 1., h: 1., dpr: 1., res: 1., shown: 1., avg: 16., slow: 0., q: 1, tab: vec![0.; NP * NF * 12], hud: [0.; 64], seed: 1, save: [0.; 8], map: Vec::new(), dirty: 0., rough: false}); }
}
/// 섬과 새를 조금씩 만든다. 1 을 돌려주면 준비 끝
#[no_mangle] pub extern "C" fn gen() -> f32 {
    let a = app(); if a.stage == 0 { let p = a.isl.step(); if p >= 1. { a.stage = 1; } return p * 0.80; }
    if a.isl.k == 4 && a.stage >= 4 { let i = a.stage - 4; let (n, g) = (species::SP.len(), a.guests.len()); if i < n + g { if i >= a.zoo.len() || i >= n { let st = style::build(if i < n { &species::SP[i].r } else { &a.guests[i - n] }); unsafe { model::RES = 0.40; } if i < a.zoo.len() { a.zoo[i].re(&st, 0.05); } else { a.zoo.push(Skin::new(&st, 0.05)); } unsafe { model::RES = 1.; } } else { a.stage = 3 + n; } a.stage += 1; return 0.83 + 0.16 * (i + 1) as f32 / (n + g) as f32; } if a.zt == 0 { a.zt = unsafe { gl::g_ftex(3 * ZV as i32, (NP * NF) as i32) }; } a.stage = 99; }
    match a.stage { 1 => { if !a.once { let nz = noise(256); a.nt = unsafe { gl::g_ntex(256, nz.as_ptr()) }; } } 2 => a.world(), 3 => { if !a.once { let st = style::build(&a.rec); a.skins.push(Skin::new(&st, 0.42)); } } 4..=13 => { let st = style::build(&species::SP[a.isl.k * species::PER + a.stage - 4].r); if a.skins.len() > a.stage - 3 { a.skins[a.stage - 3].re(&st, 0.12); } else { a.skins.push(Skin::new(&st, 0.12)); } }
        _ => { a.once = true; let nest = a.isl.hub + v3(0., 58., 40.); let mut g = Game::new(&a.isl, style::build(&a.rec), nest, a.seed); g.load(&a.isl, &a.save); if a.isl.k == 4 { let mut e = eden::Eden::new(&a.isl, &a.guests, a.seed); e.half = a.opt.0; g.eden = Some(e); g.fix = a.opt.1; } g.w = a.w; g.h = a.h; a.clear_trees(&g); g.snap(&a.isl); a.map = a.isl.map(); a.g = Some(g); return 1.; } }
    a.stage += 1; if a.isl.k == 4 { 0.80 + 0.01 * (a.stage - 1) as f32 } else { 0.80 + 0.19 * a.stage as f32 / 15. }
}
/// 여러 크기의 무늬가 겹친 이어 붙는 잡음 그림 (풀밭·모래·바위·물결)
fn noise(n: usize) -> Vec<u8> {
    let mut o = vec![0u8; n * n * 4];
    for ch in 0..4usize { let mut f = vec![0.0f32; n * n]; let (mut c, mut amp) = (if ch == 2 { 32 } else if ch == 3 { 4 } else { 6 }, 1.0f32);
        for oc in 0..(if ch == 3 { 3 } else if ch == 2 { 3 } else { 5 }) { let mut r = Rng(771 + ch as u32 * 91 + oc * 17); let g: Vec<f32> = (0..c * c).map(|_| r.f() - 0.5).collect();
            for y in 0..n { for x in 0..n { let (u, v) = (x as f32 * c as f32 / n as f32, y as f32 * c as f32 / n as f32); let (i, j) = (u as usize, v as usize); let s = |t: f32| t * t * (3. - 2. * t); let (a, b) = (s(u - i as f32), s(v - j as f32)); let q = |i: usize, j: usize| g[(j % c) * c + i % c]; f[y * n + x] += amp * lerp(lerp(q(i, j), q(i + 1, j), a), lerp(q(i, j + 1), q(i + 1, j + 1), a), b); } } c = (c * 2).min(n); amp *= 0.55; }
        let (mut lo, mut hi) = (1e9f32, -1e9f32); for v in &f { lo = lo.min(*v); hi = hi.max(*v); } for i in 0..n * n { o[i * 4 + ch] = ((f[i] - lo) / (hi - lo) * 255.) as u8; } }
    o
}
/// 다른 섬으로. 지금 섬을 치우고 새 섬을 만들기 시작한다 (gen 을 1 이 될 때까지 부른다)
#[no_mangle] pub extern "C" fn travel(k: i32) { let a = app(); a.g = None; a.bins.clear(); a.chunks.clear(); a.isl.h = Vec::new(); a.isl.w = Vec::new(); a.isl.col = Vec::new(); a.isl.nrm = Vec::new(); a.isl.trees = Vec::new(); a.isl = Island::new((k as usize).min(4)); a.stage = 0; a.save = [0.; 8]; }
#[no_mangle] pub extern "C" fn resize(w: f32, h: f32, dpr: f32) { let a = app(); let k = |w: f32, h: f32| if w / h < 0.72 { 0 } else if w / h > 1.38 { 2 } else { 1 }; let old = k(a.w, a.h); a.w = w; a.h = h; a.dpr = dpr; if let Some(g) = &mut a.g { g.w = w; g.h = h; if old != k(w, h) { g.touch(3, -1, 0., 0.); g.release(); } } }
#[no_mangle] pub extern "C" fn layout() -> i32 { let a = app(); let r = a.w / a.h; if r < 0.72 { 0 } else if r > 1.38 { 2 } else { 1 } }
#[no_mangle] pub extern "C" fn resolution() -> f32 { let a = app(); a.shown = a.res; a.res }
#[no_mangle] pub extern "C" fn touch(kind: i32, id: i32, x: f32, y: f32) { if let Some(g) = &mut app().g { g.touch(kind, id, x, y); } }
/// 낙원 섬에 함께 살 내가 만든 새. recipe_ptr 에 적힌 모습을 i 번째 손님으로 (i 가 음수면 모두 비운다)
#[no_mangle] pub extern "C" fn guest(i: i32) { let a = app(); if i < 0 { a.guests.clear(); } else if a.guests.len() < 8 { let mut r = a.rec; for v in r.iter_mut() { if !v.is_finite() { *v = 0.; } } a.guests.push(r); } }
/// 낙원 섬의 새 하나: 0 x 1 y 2 z 3 새 번호 4 하는 일 5 몸 크기 / 새의 수는 i 가 음수일 때
#[no_mangle] pub extern "C" fn zoo(i: i32, k: i32) -> f32 { let Some(e) = app().g.as_ref().and_then(|g| g.eden.as_ref()) else { return 0. }; if i < 0 { return e.b.len() as f32; } let b = &e.b[(i as usize).min(e.b.len() - 1)]; match k { 0 => b.f.pos.x, 1 => b.f.pos.y, 2 => b.f.pos.z, 3 => b.sp as f32, 4 => b.act as i32 as f32, 6 => if e.off(i as usize) { 1. } else { 0. }, _ => b.f.sc } }
/// 0 모험 시작 1 앉기/날기 2 처음 화면 3 꾸미기 열기 4 꾸미기 닫기 5 이야기 새로 시작 6 폴짝
#[no_mangle] pub extern "C" fn button(k: i32) { let a = app(); let Some(g) = a.g.as_mut() else { return }; match k { 0 => g.start(), 1 => g.perch(&a.isl), 2 => { g.go_home(); } 7 => g.tour(&a.isl, 0), 8 => g.tour(&a.isl, 1), 3 => g.edit(true), 4 => g.edit(false), 5 => { g.new_story(&a.isl, a.seed); g.go_home(); a.trees_around(); } _ => { g.me.jump(4.6); g.me.happy = 1.; } } }
#[no_mangle] pub extern "C" fn boost(on: i32) { let Some(g) = app().g.as_mut() else { return }; g.boost = on != 0 && g.mode == Mode::Fly; }
/// 0 소리 1 음악 2 위아래 반대 3 보이는 거리(0 가까이 1 보통 2 멀리)
#[no_mangle] pub extern "C" fn option(k: i32, v: f32) { let a = app(); if k == 3 { a.q = (v as usize).min(2); return; } if k == 4 { a.opt.1 = v as usize; if let Some(g) = a.g.as_mut() { g.fix = v as usize; } return; } if k == 5 { a.opt.0 = v > 0.5; if let Some(e) = a.g.as_mut().and_then(|g| g.eden.as_mut()) { e.half = v > 0.5; } return; } let Some(g) = a.g.as_mut() else { return }; let on = v > 0.5; match k { 0 => g.snd = on, 1 => g.music = on, _ => g.invert = on } }
/// 새 꾸미기: 값 하나를 바꾼다. 그림은 잠깐 모았다가 새로 만든다
#[no_mangle] pub extern "C" fn design(i: i32, v: f32) { let a = app(); a.rec[(i as usize).min(style::RN - 1)] = v; a.dirty = 0.10; a.rough = true; }
#[no_mangle] pub extern "C" fn recipe_ptr() -> *mut f32 { app().rec.as_mut_ptr() }
/// recipe_ptr 에 적힌 새로 갈아입는다
#[no_mangle] pub extern "C" fn wear() { let a = app(); for v in a.rec.iter_mut() { if !v.is_finite() { *v = 0.; } } let st = style::build(&a.rec); if let Some(s) = a.skins.get_mut(0) { s.re(&st, 0.42); } if let Some(g) = &mut a.g { g.me.st = st; g.me.jump(4.2); } a.dirty = 0.; a.rough = false; }
#[no_mangle] pub extern "C" fn random() { let a = app(); let s = a.g.as_ref().map_or(1., |g| g.time * 1000.) as u32; let mut r = Rng(s.wrapping_mul(2654435761) | 1); for _ in 0..5 { r.next(); } let mut k = |n: f32| floor(r.f() * n); let mut q = style::DEF; for (i, n) in [(0, 6.), (1, 7.), (2, 5.), (3, 8.), (4, 8.), (5, 6.), (6, 2.), (24, 9.), (25, 20.)] { q[i] = k(n); } for i in [21, 23] { q[i] = 0.15 + k(71.) * 0.01; } if k(3.) == 0. { q[22] = k(100.) * 0.01; } for i in 7..14 { q[i] = k(20.); } if q[7] == q[12] { q[12] = 6.; } if q[7] == q[8] { q[8] = 1.; } for i in 14..21 { q[i] = 0.25 + k(51.) * 0.01; } a.rec = q; wear(); }
/// 새로 시작할 때 새들의 자리를 정할 씨앗
#[no_mangle] pub extern "C" fn seed(n: u32) { app().seed = n; }
/// 도감: 새의 이름(0) 또는 인사말(1)을 js_text 로 알려 준다
#[no_mangle] pub extern "C" fn species(i: i32, k: i32) { if k == 2 { gl::text(eden::ACTS[(i as usize).min(7)]); return; } let s = &species::SP[(i as usize).min(99)]; gl::text(if k == 0 { s.name } else { s.line }); }
/// 도감의 새 모습을 꾸미기 값으로 가져온다
#[no_mangle] pub extern "C" fn copy(i: i32) { app().rec = species::SP[(i as usize).min(99)].r; }
#[no_mangle] pub extern "C" fn palette_ptr() -> *const f32 { style::PAL.as_ptr() as *const f32 }
#[no_mangle] pub extern "C" fn save_ptr() -> *mut f32 { let a = app(); if let Some(g) = &a.g { a.save = g.save(); } a.save.as_mut_ptr() }
#[no_mangle] pub extern "C" fn map_ptr() -> *const u8 { app().map.as_ptr() }
#[no_mangle] pub extern "C" fn hud_ptr() -> *const f32 { app().hud.as_ptr() }
/// 시험용: 자리 옮기기 / 시간 보내기
#[no_mangle] pub extern "C" fn warp(x: f32, y: f32, z: f32, yaw: f32) { let a = app(); let g = a.g.as_mut().unwrap(); let q = Game::surf(&a.isl, x, z); g.me.pos = v3(x, q + y, z); g.me.yaw = yaw; g.me.pitch = 0.; g.snap(&a.isl); }
#[no_mangle] pub extern "C" fn clock(t: f32) { game().play = t; }
#[no_mangle] pub extern "C" fn spot(k: i32, i: i32, c: i32) -> f32 { let g = game(); let p = match k { 0 => g.fr[i as usize].f.pos, 2 => g.rings[i as usize].p, 3 => g.ups[i as usize], 4 => g.nest, 6 => g.eden.as_ref().and_then(|e| e.feed.last()).map_or(v3(0., 0., 0.), |f| f.p), _ => g.me.pos }; [p.x, p.y, p.z][c as usize] }

struct Sky { li: [f32; 12], sky: [f32; 9], el: f32 }
fn sky(day: f32) -> Sky {
    let k: [(f32, [f32; 12], [f32; 9], f32); 8] = [
        (0.18, [1.75, 1.50, 1.20, 0.26, 0.33, 0.47, 0.15, 0.18, 0.17, 1.6, 1.4, 1.15], [0.10, 0.28, 0.68, 0.56, 0.74, 0.90, 0.85, 0.66, 0.42], 0.58),
        (0.45, [1.88, 1.74, 1.50, 0.26, 0.36, 0.52, 0.16, 0.19, 0.19, 1.6, 1.5, 1.3], [0.07, 0.25, 0.70, 0.50, 0.73, 0.94, 0.70, 0.62, 0.48], 0.85),
        (0.70, [1.95, 1.34, 0.76, 0.29, 0.32, 0.45, 0.20, 0.17, 0.14, 1.9, 1.3, 0.75], [0.12, 0.25, 0.55, 0.86, 0.70, 0.55, 1.10, 0.62, 0.26], 0.30),
        (0.86, [1.50, 0.70, 0.36, 0.32, 0.27, 0.44, 0.21, 0.14, 0.15, 1.8, 0.85, 0.5], [0.11, 0.12, 0.35, 0.90, 0.42, 0.32, 1.40, 0.55, 0.22], 0.085),
        // 낙원 섬에만 오는 밤: 달이 뜨고 별이 빛나다가 다시 아침이 된다
        (0.925, [0.62, 0.42, 0.46, 0.20, 0.21, 0.40, 0.12, 0.10, 0.14, 0.7, 0.5, 0.7], [0.05, 0.07, 0.24, 0.32, 0.20, 0.32, 0.30, 0.12, 0.14], -0.09),
        (1.00, [0.40, 0.52, 0.80, 0.13, 0.18, 0.34, 0.07, 0.09, 0.15, 0.5, 0.65, 1.0], [0.016, 0.034, 0.110, 0.070, 0.115, 0.235, 0.16, 0.20, 0.30], 0.42),
        (1.09, [0.40, 0.52, 0.80, 0.13, 0.18, 0.34, 0.07, 0.09, 0.15, 0.5, 0.65, 1.0], [0.016, 0.034, 0.110, 0.080, 0.120, 0.240, 0.14, 0.17, 0.26], 0.36),
        (1.18, [1.75, 1.50, 1.20, 0.26, 0.33, 0.47, 0.15, 0.18, 0.17, 1.6, 1.4, 1.15], [0.10, 0.28, 0.68, 0.56, 0.74, 0.90, 0.85, 0.66, 0.42], 0.58)];
    let mut i = 0; while i < 6 && day > k[i + 1].0 { i += 1; } let t = ss(day, k[i].0, k[i + 1].0); let mut li = [0.; 12]; let mut sk = [0.; 9]; for j in 0..12 { li[j] = lerp(k[i].1[j], k[i + 1].1[j], t); } for j in 0..9 { sk[j] = lerp(k[i].2[j], k[i + 1].2[j], t); } Sky { li, sky: sk, el: lerp(k[i].3, k[i + 1].3, t) }
}
fn m34(r: &M3, s: f32, p: V3) -> [f32; 12] { let a = &r.0; [a[0] * s, a[1] * s, a[2] * s, p.x, a[3] * s, a[4] * s, a[5] * s, p.y, a[6] * s, a[7] * s, a[8] * s, p.z] }
impl App {
    /// 땅, 물, 나무, 구름의 그림 재료를 그래픽카드에 올린다
    fn world(&mut self) {
        for t in [self.th, self.tc, self.tn] { if t > 0 { unsafe { gl::g_free(0, t) } } } for b in [self.tbuf, self.leafb] { if b > 0 { unsafe { gl::g_free(1, b) } } } if self.isl.k == 0 { self.isl.hub.y = self.isl.ground(0., 0.); } let i = &self.isl; self.kind = i.k; let mut hw = Vec::with_capacity(N * N * 2); for o in 0..N * N { hw.push(i.h[o]); hw.push(i.w[o]); } self.th = gl::tex2(0, N, N, gl::bytes(&hw)); self.tc = gl::tex2(1, N, N, &i.col); self.tn = gl::tex2(1, N, N, &i.nrm);
        for lod in 0..if self.once { 0 } else { 5 } { let s = 1usize << lod; let n = 64 / s; let mut m = mesh::Mesh::default(); for y in 0..=n { for x in 0..=n { m.v.extend_from_slice(&[(x * s) as f32, (y * s) as f32, 0.]); } } let w = (n + 1) as u32; for y in 0..n as u32 { for x in 0..n as u32 { let a = y * w + x; m.t.extend_from_slice(&[a, a + w, a + 1, a + 1, a + w, a + w + 1]); } }
            for e in 0..4 { for q in 0..=n { let (x, y) = [(q, 0), (q, n), (0, q), (n, q)][e]; let b = (m.v.len() / 3) as u32; m.v.extend_from_slice(&[(x * s) as f32, (y * s) as f32, 1.]); if q < n { let a = (y * (n + 1) + x) as u32; let a2 = a + if e < 2 { 1 } else { w }; m.t.extend_from_slice(&[a, a2, b, a2, b + 1, b]); } } }
            let b = gl::vbuf(&m.v); let ib = gl::ibuf(&m.t); let vao = gl::vao(); unsafe { gl::g_attr(b, 0, 3, 12, 0, 0); gl::g_ibo(ib); } self.grid.push(Shape { vao, n: m.t.len() as i32, vb: b }); }
        if !self.once { self.cbuf = gl::vbuf(&vec![0.; 1024 * 4]); }
        for cj in 0..CH { for ci in 0..CH { let (mut lo, mut hi, mut wet) = (1e9f32, -1e9f32, false); for y in (0..=64).step_by(2) { for x in (0..=64).step_by(2) { let o = (cj * 64 + y) * N + ci * 64 + x; lo = lo.min(i.h[o]); hi = hi.max(i.h[o]).max(i.w[o]); wet |= i.w[o] > 0.; } } let e = 64. * CELL; let c = v3(-S + (ci as f32 + 0.5) * e, (lo + hi) * 0.5, -S + (cj as f32 + 0.5) * e); let r = sqrt(e * e * 0.5 + (hi - lo) * (hi - lo) * 0.25); self.chunks.push(Chunk { c, r: if hi < -40. { 0. } else { r }, wet }); } }
        let nest = i.hub + v3(0., 58., 40.); let (tr, leaf) = mesh::grand(i.hub, nest, &isle::T[i.k].crown); self.leafn = (leaf.len() / 8) as i32; self.leafb = gl::vbuf(&leaf); self.lightp = i.light();
        if self.once { gl::vre(self.trunk.vb, &tr.v); return; } self.trunk = prop_shape(&tr); self.light = prop_shape(&mesh::lighthouse());
        for m in [mesh::pompom(0), mesh::pompom(1), mesh::conifer(0), mesh::conifer(1), mesh::puff(), mesh::palm(0), mesh::palm(1)] { self.tsh.push(tree_shape(&m)); } self.imp = gl::vao();
        self.nestm = prop_shape(&mesh::nest()); self.ringm = prop_shape(&mesh::ring());
        let mut r = Rng(60601); let mut g = Vec::new(); for _ in 0..15000 { g.extend_from_slice(&[r.r(0., 64.), r.r(0., 64.), r.r(0.45, 1.05), r.r(0., TAU), r.r(0.75, 1.2), r.r(0.05, 0.40), r.r(0., 6.28), r.r(0.8, 1.4)]); } let gb = gl::vbuf(&g); self.grass = gl::vao(); unsafe { gl::g_attr(gb, 0, 4, 32, 0, 1); gl::g_attr(gb, 1, 4, 32, 16, 1); }
        let mut c = Vec::new(); for _ in 0..42 { let p = v3(r.r(-4200., 4200.), r.r(400., 720.), r.r(-3900., 3900.)); let k = 5 + (r.next() % 5) as i32; let s = r.r(60., 130.); for j in 0..k { let u = j as f32 / (k - 1) as f32 * 2. - 1.; c.extend_from_slice(&[p.x + u * s * 1.7, p.y + r.r(-0.1, 0.22) * s * (1. - u * u), p.z + r.r(-0.5, 0.5) * s, s * (1. - 0.45 * u * u) * r.r(0.75, 1.1), r.f() * 7., r.f() * 7., 0.88, r.r(0.52, 0.68)]); } } self.ncl = (c.len() / 8) as i32; let cb = gl::vbuf(&c); self.cloud = gl::vao(); unsafe { gl::g_attr(cb, 0, 4, 32, 0, 1); gl::g_attr(cb, 1, 4, 32, 16, 1); }
        self.partb = gl::vbuf(&vec![0.; 400 * 12]); self.partv = gl::vao(); for k in 0..3 { unsafe { gl::g_attr(self.partb, k, 4, 48, k * 16, 1); } }
    }
    /// 친구가 있는 자리와 고리 둘레의 나무는 비운다
    fn tree_data(&mut self, g: &Game) -> Vec<f32> { let mut d = Vec::new(); for t in self.isl.trees.iter_mut() { let q = |p: V3, r: f32| { let (x, z) = (p.x - t.p.x, p.z - t.p.z); x * x + z * z < r * r }; if g.fr.iter().any(|f| q(f.home, 17.)) || g.rings.iter().any(|r| q(r.p, 15.)) { t.s = 0.; } else { t.s = t.s0; } d.extend_from_slice(&[t.p.x, t.p.y, t.p.z, t.s, t.col.x, t.col.y, t.col.z, t.rot]); } d }
    /// 새들의 자리가 바뀌면 그 둘레의 나무를 다시 비운다
    fn trees_around(&mut self) { let g = self.g.take().unwrap(); let d = self.tree_data(&g); gl::vre(self.tbuf, &d); self.g = Some(g); }
    fn clear_trees(&mut self, g: &Game) { let d = self.tree_data(g); self.tbuf = gl::vbuf(&d); let e = 2. * S / TC as f32; for j in 0..TC { for i in 0..TC { let k = j * TC + i; let (a, b) = (self.isl.tix[k], self.isl.tix[k + 1]); if a == b { continue; } let ts = &self.isl.trees[a as usize..b as usize]; let m = a + ts.iter().filter(|t| t.kind == 0).count() as u32; let (mut lo, mut hi) = (1e9f32, -1e9f32); for t in ts { lo = lo.min(t.p.y); hi = hi.max(t.p.y + 24.); } self.bins.push(TBin { c: v3(-S + (i as f32 + 0.5) * e, (lo + hi) * 0.5, -S + (j as f32 + 0.5) * e), r: sqrt(e * e * 0.5 + (hi - lo) * (hi - lo) * 0.25), a, m, b }); } } }
}
#[no_mangle] pub extern "C" fn frame(ms: f32) {
    let a = app(); if a.g.is_none() { return; } let dt = clamp(ms * 0.001, 0.001, 0.05); { let g = a.g.as_mut().unwrap(); let n = if dt > 0.026 { 2 } else { 1 }; for _ in 0..n { g.step(dt / n as f32, &a.isl); } }
    if a.dirty > 0. { a.dirty -= dt; if a.dirty <= 0. { let st = style::build(&a.rec); a.skins[0].re(&st, if a.rough { 0.16 } else { 0.42 }); a.g.as_mut().unwrap().me.st = st; if a.rough { a.rough = false; a.dirty = 0.45; } } }
    if ms < 200. { a.avg += (ms - a.avg) * 0.05; } a.slow += dt; if a.slow > 1.5 { a.slow = 0.; if a.avg > 23. && a.res > 0.55 { a.res *= 0.88; } else if a.avg < 17.6 && a.res < 1. { a.res = (a.res * 1.06).min(1.); } }
    a.draw();
}
impl App {
    fn draw(&mut self) {
        let g = self.g.as_ref().unwrap(); let c = g.view(); let sk = sky(g.day); let l = self.isl.sun; let hl = sqrt(l.x * l.x + l.z * l.z); let sd = v3(l.x / hl * cos(sk.el), sin(sk.el), l.z / hl * cos(sk.el)); let (pw, ph) = (floor(self.w * self.dpr * self.shown), floor(self.h * self.dpr * self.shown));
        let far = [1700., 3600., 6200.][self.q]; let qk = [0.65, 1., 1.35][self.q]; let sx = v3(0., 1., 0.).cross(l).nrm(); let sy = l.cross(sx); let gh = Game::surf(&self.isl, g.me.pos.x, g.me.pos.z); let gnd = [0.16 * sk.li[0], 0.20 * sk.li[1], 0.10 * sk.li[2]]; let in_nest = (g.me.pos - g.nest).len() < 7.; let bh = if in_nest { 500. } else { (g.me.pos.y - 0.9 - gh).max(0.) };
        // 공통 값. o 는 원점(새를 그릴 때는 그 새의 자리)
        let com = |p: i32, o: V3, sc: V3| { let e = c.e - o; let cam = [c.x.x, c.x.y, c.x.z, -c.x.dot(e), c.y.x, c.y.y, c.y.z, -c.y.dot(e), c.z.x, c.z.y, c.z.z, -c.z.dot(e)]; unsafe { gl::g_use(p); for (n, k) in [("uT", 0), ("uS", 1), ("uN", 3), ("uH", 4), ("uC", 5), ("uNr", 6), ("uMode", 1), ("uBo", 0), ("uBln", 0)] { gl::g_ui(gl::loc(p, n), k); } } gl::u(p, "uCam[0]", 4, &cam); gl::u(p, "uEye", 3, &[e.x, e.y, e.z]); gl::u(p, "uPrj", 4, &[c.fx, c.fy, pw, ph]); gl::u(p, "uL", 3, &[l.x, l.y, l.z]); gl::u(p, "uShC", 4, &[sc.x, sc.y, sc.z, 2.3]); gl::u(p, "uShX", 3, &[sx.x, sx.y, sx.z]); gl::u(p, "uShY", 3, &[sy.x, sy.y, sy.z]); gl::u(p, "uTime", 1, &[g.time]); gl::u(p, "uLi[0]", 3, &sk.li); gl::u(p, "uExp", 1, &[0.74]); gl::u(p, "uSky[0]", 3, &sk.sky); gl::u(p, "uSd", 3, &[sd.x, sd.y, sd.z]); gl::u(p, "uFar", 1, &[far]); gl::u(p, "uGnd", 3, &gnd); gl::u(p, "uStar", 1, &[g.dark()]); gl::u(p, "uFlo", 4, &[FLOW.0, FLOW.1, FLOW.2, (self.kind == 4) as i32 as f32]); gl::u(p, "uLava", 1, &[(self.kind == 2) as i32 as f32]); gl::u(p, "uBird", 4, &[g.me.pos.x, bh, g.me.pos.z, g.skim]); };
        let z = V3::default(); let lx = sqrt(1. + 1. / (c.fx * c.fx)); let ly = sqrt(1. + 1. / (c.fy * c.fy)); let see = |p: V3, r: f32| { let d = p - c.e; let v = v3(d.dot(c.x), d.dot(c.y), d.dot(c.z)); v.z > -r && v.z < far * 1.06 + r && abs(v.x) < v.z / c.fx + r * lx && abs(v.y) < v.z / c.fy + r * ly };
        let nt = self.skins[0].nt; let mut tab = core::mem::take(&mut self.tab);
        unsafe {
            // 새의 그림자
            let ctr = v3(0., g.me.hop + 0.05, 0.); g.me.table(&self.skins[0].m, &mut tab); gl::texup(self.tt, 3, (NP * NF) as i32, &tab); let bird = |p: i32, m: &Model, f: &flyer::Flyer| { let (e0, e1) = (f.eye(m, 0), f.eye(m, 1)); gl::u(p, "uDent[0]", 4, &[0.; 16]); gl::u(p, "uLean", 3, &[0., 0., 0.]); gl::u(p, "uFace", 4, &[f.gape, 0., 0., 0.]); gl::u(p, "uEyeC[0]", 4, &[e0[0], e0[1], e0[2], e0[3], e1[0], e1[1], e1[2], e1[3]]); gl::u(p, "uBeakC", 3, &[m.beak.x, m.beak.y, m.beak.z + 0.02]); gl::u(p, "uHappy", 1, &[clamp(f.happy * 3., 0., 1.)]); };
            gl::g_target(self.sh, 1024, 1024); gl::g_state(1, 0); com(self.pr[0], g.me.pos, ctr); bird(self.pr[0], &self.skins[0].m, &g.me); gl::g_draw(self.skins[0].vm, 0, nt, 0, 1);
            gl::g_target(-1, pw as i32, ph as i32); gl::g_tex(1, self.sh); gl::g_tex(3, self.nt); gl::g_tex(4, self.th); gl::g_tex(5, self.tc); gl::g_tex(6, self.tn);
            // 새들
            for i in 0..=g.fr.len() { let (f, s) = if i == 0 { (&g.me, &self.skins[0]) } else { (&g.fr[i - 1].f, &self.skins[i]) }; let d = (f.pos - c.e).len(); if i > 0 && (g.mode == Mode::Edit || d > 420. * qk || !see(f.pos, 3.)) { continue; } if i > 0 { f.table(&s.m, &mut tab); gl::texup(self.tt, 3, (NP * NF) as i32, &tab); } gl::g_tex(0, self.tt); gl::g_state(1, 0); let sc = if i == 0 { ctr } else { v3(1e4, 1e4, 1e4) }; let (p, q) = (self.pr[1], self.pr[2]); com(p, f.pos, sc); bird(p, &s.m, f); gl::g_draw(s.vm, 0, s.nt, 0, 1);
                if d < 90. { com(q, f.pos, sc); bird(q, &s.m, f); gl::u(q, "uBr[0]", 4, &[0.; 8]); gl::u(q, "uBrV", 3, &[0., 1., 0.]); let tot = s.nf; let cnt = floor(tot * clamp(16. / d, 0.25, 1.)); gl::u(q, "uWid", 1, &[0.0103 * sqrt(250000. / cnt).min(3.6)]); gl::g_draw(s.vf, 1, 5, cnt as i32, 0); } }
            // 낙원 섬의 새들: 보이는 새만, 몸짓 표는 한꺼번에 올린다. 털은 가까운 열두 마리만
            let mut shade: Vec<f32> = Vec::new(); if let (Some(e), true) = (&g.eden, g.mode != Mode::Edit) {
                let mut v: Vec<(f32, usize)> = Vec::new(); for (i, b) in e.b.iter().enumerate() { if e.off(i) { continue; } let d = (b.f.pos - c.e).len(); if d < 620. * qk && see(b.f.pos, 2.6 * b.f.sc) { v.push((d, i)); } } v.sort_unstable_by(|a, b| a.0.partial_cmp(&b.0).unwrap()); v.truncate(ZV); let n = v.len();
                if n > 0 { let w = n * 12; let h = NP * NF; let mut all = vec![0.0f32; w * h]; for (k, (_, i)) in v.iter().enumerate() { let b = &e.b[*i]; b.f.table(&self.zoo[b.sp].m, &mut tab); for r in 0..h { all[r * w + k * 12..r * w + k * 12 + 12].copy_from_slice(&tab[r * 12..r * 12 + 12]); } if shade.len() < 48 && b.f.air.x < 0.9 && !b.wet() { let p = b.f.pos; let up = (p.y - 0.9 * b.f.sc - self.isl.ground(p.x, p.z)).max(0.); if up < 3. { shade.extend_from_slice(&[p.x, p.z, 0.82 * b.f.sc + up * 0.1, 0.66 * (1. - up / 3.)]); } } } gl::texup(self.zt, 3 * n as i32, h as i32, &all); gl::g_tex(0, self.zt);
                    let far1 = v3(1e4, 1e4, 1e4); let mv = |p: i32, o: V3| { let e = c.e - o; gl::u(p, "uCam[0]", 4, &[c.x.x, c.x.y, c.x.z, -c.x.dot(e), c.y.x, c.y.y, c.y.z, -c.y.dot(e), c.z.x, c.z.y, c.z.z, -c.z.dot(e)]); gl::u(p, "uEye", 3, &[e.x, e.y, e.z]); };
                    gl::g_state(1, 0); let p = self.pr[1]; com(p, z, far1); for (k, (_, i)) in v.iter().enumerate() { let b = &e.b[*i]; let s = &self.zoo[b.sp]; mv(p, b.f.pos); gl::g_ui(gl::loc(p, "uBo"), k as i32 * 3); bird(p, &s.m, &b.f); gl::g_draw(s.vm, 0, s.nt, 0, 1); }
                    let q = self.pr[2]; com(q, z, far1); gl::u(q, "uBr[0]", 4, &[0.; 8]); gl::u(q, "uBrV", 3, &[0., 1., 0.]); for (k, (d, i)) in v.iter().enumerate().take(12) { let b = &e.b[*i]; let l = d / b.f.sc; if l > 75. { continue; } let s = &self.zoo[b.sp]; mv(q, b.f.pos); gl::g_ui(gl::loc(q, "uBo"), k as i32 * 3); bird(q, &s.m, &b.f); let cnt = floor(s.nf * clamp(14. / l, 0.3, 1.)); gl::u(q, "uWid", 1, &[0.0103 * b.f.sc * sqrt(250000. / cnt).min(3.9)]); gl::g_draw(s.vf, 1, 5, cnt as i32, 0); } } }
            // 할아버지 나무, 둥지, 고리
            let id = M3::diag(1., 1., 1.); let p = self.pr[9]; com(p, z, z); let prop = |s: &Shape, m: [f32; 12], em: [f32; 4]| { gl::u(p, "uM[0]", 4, &m); gl::u(p, "uEm", 4, &em); gl::g_draw(s.vao, 0, s.n, 0, 1); };
            let hub = self.isl.hub; if let Some(q) = self.lightp { if see(q + v3(0., 25., 0.), 32.) { prop(&self.light, m34(&id, 1., q), [0.12, 0.12, 0.12, 0.]); } } if see(hub + v3(0., 60., 0.), 90.) { prop(&self.trunk, m34(&id, 1., z), [0., 0., 0., 1.]); prop(&self.nestm, m34(&id, 1., g.nest + v3(0., 0., 0.)), [0., 0., 0., 0.4]); }
            for r in &g.rings { if r.got <= 0. && see(r.p, 8.) && (r.p - c.e).len() < 1500. * qk { prop(&self.ringm, m34(&M3::ry(r.yaw), 1. + 0.03 * sin(g.time * 3. + r.p.x), r.p), [0.75, 0.62, 0.40, 0.]); } }
            // 나무
            let mut runs: [Vec<(u32, u32)>; 6] = Default::default(); for b in &self.bins { if !see(b.c, b.r) { continue; } let d = ((b.c - c.e).len() - b.r * 0.7).max(0.); let lod = if d < 60. * qk { 0 } else if d < 330. * qk { 1 } else { 2 }; if b.m > b.a { runs[lod * 2].push((b.a, b.m)); } if b.b > b.m { runs[lod * 2 + 1].push((b.m, b.b)); } }
            let p = self.pr[6]; com(p, z, z); gl::g_state(1, 0); let pm = self.kind == 2 || self.kind == 3; for (r, s) in [(0, 0), (1, if pm { 5 } else { 2 }), (2, 1), (3, if pm { 6 } else { 3 })] { for (x, y) in &runs[r] { gl::g_many(self.tsh[s].vao, 0, self.tsh[s].n, (*y - *x) as i32, 1, self.tbuf, 3, *x as i32 * 32); } } if see(hub + v3(0., 90., 0.), 75.) { gl::g_many(self.tsh[4].vao, 0, self.tsh[4].n, self.leafn, 1, self.leafb, 3, 0); }
            let p = self.pr[7]; com(p, z, z); for r in 4..6 { gl::u(p, "uCon", 1, &[if r == 5 && pm { 2. } else { (r - 4) as f32 }]); for (x, y) in &runs[r] { gl::g_many(self.imp, 1, 4, (*y - *x) as i32, 0, self.tbuf, 3, *x as i32 * 32); } }
            // 땅과 강
            let mut inst: Vec<f32> = Vec::new(); let mut cnt = [0i32; 7]; let mut lists: [Vec<usize>; 7] = Default::default(); for (i, k) in self.chunks.iter().enumerate() { if k.r <= 0. || !see(k.c, k.r) { continue; } let d = ((k.c - c.e).len() - k.r * 0.8).max(0.); let lod = if d < 260. * qk { 0 } else if d < 700. * qk { 1 } else if d < 1500. * qk { 2 } else if d < 2900. { 3 } else { 4 }; lists[lod].push(i); if k.wet { lists[if d < 900. { 5 } else { 6 }].push(i); } }
            for (l, v) in lists.iter().enumerate() { for i in v { let s = (1 << l.min(4)) as f32; inst.extend_from_slice(&[((i % CH) * 64) as f32, ((i / CH) * 64) as f32, 6. + 7. * s, 0.]); } cnt[l] = v.len() as i32; } if !inst.is_empty() { gl::vsub(self.cbuf, &inst); }
            let p = self.pr[4]; com(p, z, z); if !shade.is_empty() { gl::u(p, "uBl[0]", 4, &shade); gl::g_ui(gl::loc(p, "uBln"), shade.len() as i32 / 4); } let mut off = 0; for l in 0..5 { if cnt[l] > 0 { gl::g_many(self.grid[l].vao, 0, self.grid[l].n, cnt[l], 1, self.cbuf, 1, off * 16); } off += cnt[l]; }
            if g.cam.y - Game::surf(&self.isl, g.cam.x, g.cam.z) < 70. { com(self.pr[8], z, z); gl::g_draw(self.grass, 1, 5, [5000, 10000, 15000][self.q], 0); }
            let p = self.pr[5]; com(p, z, z); gl::u(p, "uEm", 4, &[0.; 4]); gl::g_ui(gl::loc(p, "uRiv"), 1); for l in 5..7 { if cnt[l] > 0 { gl::g_many(self.grid[l - 5].vao, 0, self.grid[l - 5].n, cnt[l], 1, self.cbuf, 1, off * 16); } off += cnt[l]; } gl::g_ui(gl::loc(p, "uRiv"), 0); gl::g_draw(self.ve, 1, 4, 0, 0);
            gl::g_state(3, 0); com(self.pr[3], z, z); gl::g_draw(self.ve, 0, 3, 0, 0);
            // 비치는 것들
            gl::g_state(2, 1); com(self.pr[10], z, z); gl::g_draw(self.cloud, 1, 4, self.ncl, 0);
            gl::g_state(2, 2); let p = self.pr[11]; com(p, z, z); if matches!(g.mode, Mode::Fly | Mode::Perch) { for (i, f) in g.fr.iter().enumerate() { if f.s == Fs::Lost { gl::u(p, "uBm", 4, &[f.home.x, f.home.y, f.home.z, 6.]); let k = isle::T[self.kind].fc[i % 4]; gl::u(p, "uBc", 4, &[k[0], k[1], k[2], 420.]); gl::g_draw(self.ve, 1, 4, 0, 0); } } if g.eden.is_none() && g.found() == species::PER && !g.ended { gl::u(p, "uBm", 4, &[g.nest.x, g.nest.y, g.nest.z, 6.]); gl::u(p, "uBc", 4, &[1., 0.82, 0.45, 420.]); gl::g_draw(self.ve, 1, 4, 0, 0); } }
            let mut d: Vec<f32> = Vec::new(); if let Some(e) = &g.eden { for f in &e.feed { let n = (30. * f.left.max(0.)) as usize; if (f.p - c.e).len() > 90. { continue; } for i in 0..n { let a = i as f32 * 2.39996; let r = 0.30 * sqrt(i as f32) * ss(f.age, 0.2, 0.7); let (x, z) = (f.p.x + cos(a) * r, f.p.z + sin(a) * r); let y = if f.wet { f.p.y + 0.03 } else { self.isl.ground(x, z) + 0.06 }; d.extend_from_slice(&[x, y, z, 0.075, a, 5., 1., 0., 0.98, 0.80, 0.36, ss(f.age, 0.2, 0.6)]); } } }
            for q in g.parts.iter().take(300) { let t = q.life / q.max; let s = q.size * ss(t, 0., 0.12); let fl = if q.kind == 6. || q.kind == 7. { 0.35 + 0.65 * abs(sin(q.life * 3. + q.rot)) } else { 1. }; let al = (1. - ss(t, 0.65, 1.)) * if q.kind == 5. { 0.85 } else if q.kind == 4. { 0.55 } else { 1. }; d.extend_from_slice(&[q.p.x, q.p.y, q.p.z, s, q.rot, q.kind, fl, 0., q.col[0], q.col[1], q.col[2], al]); }
            if !d.is_empty() { d.truncate(390 * 12); gl::vsub(self.partb, &d); gl::g_state(2, 1); com(self.pr[12], z, z); gl::g_draw(self.partv, 1, 4, (d.len() / 12) as i32, 0); }
        }
        self.tab = tab;
        // 화면 위 표시에 쓸 값
        let h = &mut self.hud; h[0] = g.mode as i32 as f32; h[1] = g.found() as f32; h[2] = (0..g.fr.len()).map(|i| if g.fr[i].s != Fs::Lost { (1 << i) as f32 } else { 0. }).sum(); h[3] = 0.; if let Some((p, i)) = g.goal() { let d = p - c.e; let v = v3(d.dot(c.x), d.dot(c.y), d.dot(c.z)); let (mut x, mut y) = (v.x * c.fx, v.y * c.fy); let zz = abs(v.z).max(0.1); x /= zz; y /= zz; let on = v.z > 0. && abs(x) < 0.86 && abs(y) < 0.80; if !on { if v.z <= 0. { if abs(x) < 0.2 { x = if v.x < 0. { -1. } else { 1. }; } y = -0.3; } let k = (abs(x) / 0.86).max(abs(y) / 0.80).max(1e-3); if k > 1. || v.z <= 0. { x /= k; y /= k; } } h[3] = if on { 1. } else { 2. }; h[4] = (x * 0.5 + 0.5) * self.w; h[5] = (0.5 - y * 0.5) * self.h; h[6] = (p - g.me.pos).len(); h[7] = i as f32; h[8] = atan2(-y, x); }
        h[9] = g.can_perch(&self.isl) as i32 as f32; let s = g.stick_view(); h[10..14].copy_from_slice(&s); h[14] = g.play; h[15] = g.me.pos.x / S; h[16] = g.me.pos.z / S; h[17] = g.me.yaw; h[18] = g.ended as i32 as f32; h[19] = self.res; let ms = if self.kind == 4 { S / MK } else { S }; h[15] = g.me.pos.x / ms; h[16] = g.me.pos.z / ms; h[20] = -1.; if let (Some(i), Some(e)) = (g.watch, &g.eden) { h[20] = e.b[i].sp as f32; h[21] = e.b[i].act as i32 as f32; } for i in 0..g.fr.len() { h[40 + i * 2] = g.fr[i].f.pos.x / S; h[41 + i * 2] = g.fr[i].f.pos.z / S; } let tm = g.team(); for i in 0..4 { h[34 + i] = tm.get(i).map_or(-1., |v| *v as f32); } h[28] = g.me.pos.y; h[29] = g.me.pitch; h[30] = g.me.sq.x; h[31] = self.avg; h[32] = g.nest.x / ms; h[33] = g.nest.z / ms;
    }
}
