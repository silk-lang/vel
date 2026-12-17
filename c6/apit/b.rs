trait T { fn g<U: Into<u32>>(&self, x: U) -> u32; }
struct S;
impl T for S { fn g<U: Into<u32>>(&self, x: U) -> u32 { x.into() + 1 } }
fn main() { println!("{}", S.g(4u8)); }
