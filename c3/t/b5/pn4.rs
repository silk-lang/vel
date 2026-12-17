fn f() -> &'static usize { let x = 1u8; &(&x as *const u8 as usize) }
fn main() { println!("{}", f()); }
