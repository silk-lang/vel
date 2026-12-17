struct P { a: u32, b: u32 }
const fn f() -> u32 { let mut p = P { a: 1, b: 2 }; unsafe { core::ptr::write(&mut p.b, 5) }; p.a + p.b }
const C: u32 = f();
fn main() { println!("{}", C); }
