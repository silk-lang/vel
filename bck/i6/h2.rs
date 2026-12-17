fn f(x: u8) -> &'static [u8; 4] { &[x; 4] } fn main() { println!("{:?}", f(3)); }
