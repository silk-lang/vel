trait Tr { fn f(&self) -> u8; }
impl Tr for u8 { fn f(&self) -> u8 { 1 } }
impl Tr for u16 { fn f(&self) -> u8 { 2 } }
fn main() { let x = 5; println!("{}", x.f()); }
