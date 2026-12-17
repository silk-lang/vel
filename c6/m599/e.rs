struct S<T>(T);
impl<T: Copy> S<T> { fn inner(&self) -> T { self.0 } }
fn main() { let s = S(S(4u8)); let _ = s.inner(); }
