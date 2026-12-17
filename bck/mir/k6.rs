const fn w(p: *mut u32, v: u32) { unsafe { *p = v } }
const fn f() -> u32 { let mut x = 1u32; w(&mut x, 5); x }
const C: u32 = f();
fn main() { println!("{}", C); }
