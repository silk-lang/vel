struct S<T>(T);
impl<T> S<T> { const C: u8 = 1; }
fn main() { println!("{}", S::<u8>::C); }
