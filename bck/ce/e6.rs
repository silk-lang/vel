const fn f() -> u32 { let mut x = 1u32; let r = &mut x; unsafe { core::ptr::write(r, 5) }; x }
const C: u32 = f();
fn main() { println!("{}", C); }
