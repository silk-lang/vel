const unsafe fn w<T: Copy>(p: *mut T, v: T) { *p = v }
const fn f() -> u32 { let mut x = 1u32; unsafe { w::<u32>(&mut x, 5) }; x }
const C: u32 = f();
fn main() { println!("{}", C); }
