struct D<'a>(&'a u8);
impl Drop for D<'_> { fn drop(&mut self) {} }
fn main() { let mut x = 1u8; let mut d = D(&x); x = 2; d = D(&5); let _ = &d; let _ = x; }
