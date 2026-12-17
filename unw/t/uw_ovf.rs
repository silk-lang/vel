// Overflow checks (compare at -O0 only: rustc's reference build has overflow checks on).
// Panics from inline arithmetic checks inside scopes holding Drop values.
use std::panic::{self, AssertUnwindSafe};
struct E(u32);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
#[inline(never)]
fn div(a: i32, b: i32) -> i32 { let _g = E(10); let x = E(11); let r = a / b; drop(x); r }
#[inline(never)]
fn rem(a: i32, b: i32) -> i32 { let _g = E(12); a % b }
#[inline(never)]
fn idx(v: &[u8], i: usize) -> u8 { let _g = E(13); let s = String::from("s"); let r = v[i]; println!("{}", s); r }
#[inline(never)]
fn add(a: u8, b: u8) -> u8 { let _g = E(14); let c = a + b; let _h = E(15); c * 2 }
#[inline(never)]
fn neg(a: i8) -> i8 { let _g = E(16); -a }
#[inline(never)]
fn shl(a: u32, b: u32) -> u32 { let _g = E(17); a << b }
#[inline(never)]
fn nested(a: u8) -> u8 { let v = vec![E(18), E(19)]; let mut t = 0u8; for e in v.iter() { t = t + a * (e.0 as u8); } t }
#[inline(never)]
fn mindiv(a: i32, b: i32) -> i32 { let _g = E(20); a / b }
fn main() {
    panic::set_hook(Box::new(|i| { let p = i.payload(); println!("hook: {} {}", p.downcast_ref::<&str>().map(|s| s.to_string()).or(p.downcast_ref::<String>().cloned()).unwrap_or("?".into()), i.location().map(|l| l.line()).unwrap_or(0)); }));
    let z = std::hint::black_box(0);
    let r = panic::catch_unwind(AssertUnwindSafe(|| { let _o = E(5); add(200, 100 + z as u8) }));
    println!("add {:?}", r.is_err());
    let r = panic::catch_unwind(AssertUnwindSafe(|| { let _o = E(6); neg(-128 + z as i8) }));
    println!("neg {:?}", r.is_err());
    let r = panic::catch_unwind(AssertUnwindSafe(|| { let _o = E(7); shl(1, 40 + z as u32) }));
    println!("shl {:?}", r.is_err());
    let r = panic::catch_unwind(AssertUnwindSafe(|| { let _o = E(8); nested(200 + z as u8) }));
    println!("nested {:?}", r.is_err());
    let r = panic::catch_unwind(AssertUnwindSafe(|| { let _o = E(9); let w = E(30); let k = 250u8 + z as u8; let q = k + 10; drop(w); q }));
    println!("inline {:?}", r.is_err());
    println!("end");
}
