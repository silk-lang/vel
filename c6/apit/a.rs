trait T { fn g(&self, x: impl Into<u32>) -> u32; }
struct S;
impl T for S { fn g(&self, x: impl Into<u32>) -> u32 { x.into() + 1 } }
fn main() { println!("{}", S.g(4u8)); println!("{}", S.g(5u16)); }
