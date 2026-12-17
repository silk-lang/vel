fn f(x: &u8) -> &dyn Fn(&u8) -> &u8 { todo!() } fn g(x: &u8) -> Box<dyn Fn(u8) -> u8 + '_> { todo!() } fn main() {}
