struct S<T>(T);
impl<T> S<T> { const C: u8 = 1; fn g(x: u8) -> u8 { if x == Self::C { 1 } else { 2 } } }
fn main() { println!("{} {}", S::<u8>::g(1), S::<u8>::C); }
