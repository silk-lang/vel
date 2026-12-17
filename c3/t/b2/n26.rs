struct W<'a> { v: Vec<&'a u8> }
impl<'a> W<'a> { fn add(&mut self) { let l = 3u8; self.v.push(&l); } }
fn main() { let mut w = W { v: vec![] }; w.add(); println!("{}", w.v.len()); }
