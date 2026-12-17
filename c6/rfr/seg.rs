struct B(u8);
impl B { fn d(self: &Box<Self>, k: &[u8]) -> &u8 { let _ = k.len(); &self.0 } }
fn main() { println!("{}", Box::new(B(3)).d(&[1])); }
