fn f(x: impl Fn(&u8) -> &u8) -> u8 { 1 } fn g(x: impl Iterator<Item = &'static u8>) {} fn main() {}
