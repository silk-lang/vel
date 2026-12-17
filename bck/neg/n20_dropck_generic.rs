struct G<T>(T);
impl<T> Drop for G<T> { fn drop(&mut self) {} }
fn main() { let mut x = 1u8; let g = G(&x); x = 2; let _ = x; }
