struct S<T>(T);
impl<T> S<T> { fn m(&self) -> u32 { struct X(T); 1 } }
fn main() { S(1).m(); }
