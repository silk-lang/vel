trait Tr { fn f(&self) -> u8; }
impl Tr for String { fn f(&self) -> u8 { 1 } }
fn main() { let x = 5; println!("{}", x.f()); }
