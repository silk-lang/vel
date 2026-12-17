const fn f() -> u32 { let mut x = 1u32; unsafe { core::ptr::write(&mut x as *mut u32, 5) }; x }
const C: u32 = f();
fn main() { println!("{}", C); }
