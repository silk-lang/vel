struct S<T>(T);
impl<T> S<T> { const C: u8 = 1; fn f(x: u8) -> u8 { match x { Self::C => 1, _ => 2 } } }
fn main() { println!("{}", S::<u8>::f(1)); }
