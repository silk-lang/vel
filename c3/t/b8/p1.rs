const fn f() -> u32 { let mut x = 1u32; let p = &mut x as *mut u32; unsafe { *p = 7; } x }
const fn g() -> u32 { let mut x = 1u32; let p = &mut x as *mut u32; unsafe { core::ptr::read(p) } }
const C: u32 = f(); const D: u32 = g();
fn main() { println!("{} {}", C, D); }
