struct S<T>(T);
impl S<u8> { fn inner(&self) -> u8 { self.0 } }
fn main() { let s = S(1u16); let _ = s.inner(); }
