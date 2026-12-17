trait Mk { fn it(&self) -> impl Iterator<Item = u8>; }
struct A(u8);
impl Mk for A { fn it(&self) -> impl Iterator<Item = u8> { 0..self.0 } }
fn main() { let a = A(3); let r: std::ops::Range<u8> = a.it(); }
