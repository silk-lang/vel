struct S<T>(T);
impl<T: Copy> S<T> { const fn inner(&self) -> T { self.0 } }
const V: S<u8> = S(S(4u8)).inner();
fn main() {}
