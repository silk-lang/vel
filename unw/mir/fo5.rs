struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
#[inline(never)] fn call<F: FnOnce()>(f: F) { f(); println!("after call"); }
fn main() { let q = D("q"); call(move || { let _b = &q; }); }
