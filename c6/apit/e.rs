trait T { fn g(&self, x: impl Into<u32>) -> u32 { x.into() * 2 } }
struct S;
impl T for S {}
fn main() { println!("{}", S.g(4u8)); }
