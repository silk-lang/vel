const fn f() -> u32 { let mut x = 1u32; let p = &mut x as *mut u32; unsafe { *p = 5 }; x }
const C: u32 = f();
fn main() { println!("{}", C); }
