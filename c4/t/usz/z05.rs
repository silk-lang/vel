trait T { fn f(x: [u8]) where Self: Sized; fn g(&self, y: &[u8]) -> usize { y.len() } }
impl T for i32 { fn f(_x: [u8]) {} }
fn main() {}
