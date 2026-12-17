struct S { v: Vec<u8> }
impl S { fn it(&self) -> impl Iterator<Item = u8> { self.v.iter().copied() } }
fn main() { S { v: vec![] }.it().count(); }
