struct S<T>(T);
trait Tr { fn m(&self) -> u8 { 1 } }
impl<T: Copy> Tr for S<T> {}
fn main() { let s = S(S(4u8)); let _ = s.m(); }
