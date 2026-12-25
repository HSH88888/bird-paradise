//! 화면 출력 통로. 브라우저의 WebGL2 와 소리 출력만 바깥 함수로 부른다
#[link(wasm_import_module = "env")]
extern "C" {
    fn g_prog(v: *const u8, vl: usize, f: *const u8, fl: usize) -> i32;
    fn g_buf(t: i32, p: *const u8, n: usize) -> i32;
    /// 이미 있는 버퍼의 내용을 통째로 바꾼다
    fn g_re(t: i32, b: i32, p: *const u8, n: usize);
    fn g_sub(t: i32, b: i32, p: *const u8, n: usize);
    fn g_vao() -> i32;
    pub fn g_attr(buf: i32, loc: i32, size: i32, stride: i32, off: i32, div: i32);
    pub fn g_ibo(buf: i32);
    fn g_loc(p: i32, s: *const u8, l: usize) -> i32;
    pub fn g_use(p: i32);
    fn g_u(l: i32, n: i32, p: *const f32, c: usize);
    pub fn g_ui(l: i32, v: i32);
    pub fn g_ftex(w: i32, h: i32) -> i32;
    fn g_ftexup(t: i32, w: i32, h: i32, p: *const f32);
    pub fn g_shadow(sz: i32) -> i32;
    pub fn g_target(shadow: i32, w: i32, h: i32);
    pub fn g_tex(unit: i32, t: i32);
    pub fn g_state(depth: i32, blend: i32);
    pub fn g_draw(vao: i32, mode: i32, n: i32, inst: i32, indexed: i32);
    /// 자료 그림: 0 = 높이(RG32F), 1 = 색(RGBA8, 작은 단계 포함)
    fn g_tex2(k: i32, w: i32, h: i32, p: *const u8) -> i32;
    /// 같은 모양 여러 개. buf 가 있으면 loc, loc+1 (vec4 둘) 을 off 부터 읽는다
    pub fn g_many(vao: i32, mode: i32, n: i32, inst: i32, indexed: i32, buf: i32, loc: i32, off: i32);
    /// 다 쓴 그림(0)이나 버퍼(1)를 치운다
    pub fn g_free(k: i32, h: i32);
    pub fn js_wind(v: f32);
    pub fn js_event(k: i32, v: f32);
    fn js_play(p: *const f32, n: usize, rate: f32);
    fn js_text(p: *const u8, n: usize);
    fn js_say(p: *const u8, n: usize);
    pub fn g_ntex(sz: i32, p: *const u8) -> i32;
}
pub fn prog(v: &str, f: &str) -> i32 { unsafe { g_prog(v.as_ptr(), v.len(), f.as_ptr(), f.len()) } }
pub fn vbuf(d: &[f32]) -> i32 { unsafe { g_buf(0, d.as_ptr() as *const u8, d.len() * 4) } }
pub fn ibuf(d: &[u32]) -> i32 { unsafe { g_buf(1, d.as_ptr() as *const u8, d.len() * 4) } }
pub fn vsub(b: i32, d: &[f32]) { unsafe { g_sub(0, b, d.as_ptr() as *const u8, d.len() * 4) } }
pub fn vao() -> i32 { unsafe { g_vao() } }
pub fn loc(p: i32, s: &str) -> i32 { unsafe { g_loc(p, s.as_ptr(), s.len()) } }
pub fn u(p: i32, s: &str, n: i32, d: &[f32]) { unsafe { g_u(loc(p, s), n, d.as_ptr(), d.len() / n as usize) } }
pub fn texup(t: i32, w: i32, h: i32, d: &[f32]) { unsafe { g_ftexup(t, w, h, d.as_ptr()) } }
pub fn play(d: &[f32], rate: f32) { unsafe { js_play(d.as_ptr(), d.len(), rate) } }
pub fn say(s: &str) { unsafe { js_say(s.as_ptr(), s.len()) } }
pub fn tex2(k: i32, w: usize, h: usize, d: &[u8]) -> i32 { unsafe { g_tex2(k, w as i32, h as i32, d.as_ptr()) } }
pub fn bytes(d: &[f32]) -> &[u8] { unsafe { core::slice::from_raw_parts(d.as_ptr() as *const u8, d.len() * 4) } }
pub fn vre(b: i32, d: &[f32]) { unsafe { g_re(0, b, d.as_ptr() as *const u8, d.len() * 4) } }
pub fn ire(b: i32, d: &[u32]) { unsafe { g_re(1, b, d.as_ptr() as *const u8, d.len() * 4) } }
pub fn text(s: &str) { unsafe { js_text(s.as_ptr(), s.len()) } }
