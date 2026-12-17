struct D<'a>(&'a u8);
impl Drop for D<'_> { fn drop(&mut self) {} }
fn main() { let mut x = 1u8; let v = vec![D(&x)]; x = 2; let _ = x; }
