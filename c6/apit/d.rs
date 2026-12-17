trait T { fn g(&self, x: impl Into<u32>) -> u32; }
struct S;
impl T for S { fn g<>(&self, x: impl Into<u32>) -> u32 { x.into() + 1 } }
fn h<X: T>(x: &X) -> u32 { x.g(3u8) }
fn main() { println!("{}", h(&S)); }
