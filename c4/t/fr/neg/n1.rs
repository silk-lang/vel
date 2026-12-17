fn f() -> impl Fn(u8) -> u16 { |x| x } fn main() { println!("{}", f()(1)); }
