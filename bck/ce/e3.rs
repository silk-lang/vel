const fn f() -> u32 { let mut x = [1u32, 2]; unsafe { core::ptr::write(&mut x[1], 5) }; x[0] + x[1] }
static C: u32 = f();
fn main() { println!("{}", C); }
