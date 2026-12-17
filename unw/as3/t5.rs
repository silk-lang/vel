struct A(u8);
impl A { fn it(&self) -> impl Iterator<Item = u8> { 0..self.0 } }
fn main() { let a = A(3); let mut i = a.it(); println!("{:?}", i.next()); }
