fn f(x: u8) -> &'static u32 { &(x as u32) } fn main() { println!("{}", f(3)); }
