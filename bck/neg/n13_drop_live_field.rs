struct D<'a>(&'a u8);
impl Drop for D<'_> { fn drop(&mut self) {} }
struct W<'a> { d: D<'a>, k: u8 }
fn main() { let mut x = 1u8; let mut w = W { d: D(&x), k: 1 }; x = 2; w.d = D(&5); let _ = x; let _ = w.k; }
