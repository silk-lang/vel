struct S;
impl S { fn g(&self, x: impl Into<u32>) -> u32 { x.into() + 1 } }
fn main() { println!("{}", S.g(4u8)); }
