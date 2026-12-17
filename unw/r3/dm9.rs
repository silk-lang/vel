use std::ops::Deref;
struct W(Vec<u8>);
impl Deref for W { type Target = Vec<u8>; fn deref(&self) -> &Vec<u8> { &self.0 } }
fn main() { let mut w = W(vec![]); w.push(1); }
