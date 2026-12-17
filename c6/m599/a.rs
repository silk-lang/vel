struct S<T>(T);
impl S<u8> { fn inner(&self) -> u8 { self.0 } }
fn main() { let s = S(S(1u8)); let _ = s.inner(); }
