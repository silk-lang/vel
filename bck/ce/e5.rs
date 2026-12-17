const fn f() -> (u32, u32) { let mut x = (1u32, 2u32); unsafe { core::ptr::write(&mut x, (3, 4)) }; x }
const C: (u32, u32) = f();
fn main() { println!("{:?}", C); }
