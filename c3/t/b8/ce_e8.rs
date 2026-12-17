const fn f() -> u32 { let mut x = 1u32; unsafe { (&mut x as *mut u32).write(6) }; x }
const C: u32 = f();
fn main() { println!("{}", C); }
