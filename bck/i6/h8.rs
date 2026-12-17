fn f() -> &'static u32 { let x = 3u32; &(x as u32) }
fn main() { println!("{}", f()); }
