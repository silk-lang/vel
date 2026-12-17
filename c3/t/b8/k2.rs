const fn g() -> (u32, u32) { let mut a = 3u32; let old = core::mem::replace(&mut a, 9); (old, a) }
const G: (u32, u32) = g();
fn main() { println!("{:?}", G); }
