struct D<'a>(&'a u8);
impl Drop for D<'_> { fn drop(&mut self) {} }
struct W<'a> { d: Option<D<'a>>, k: String }
fn main() { let mut x = 1u8; let w = W { d: Some(D(&x)), k: String::new() }; x = 2; let _ = x; }
