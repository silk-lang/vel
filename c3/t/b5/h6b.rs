fn f() -> &'static (i8, u64, char) { &(-3i32 as i8, -1i8 as u64, 97u8 as char) }
fn main() { println!("{:?}", f()); }
