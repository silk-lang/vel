trait Tr { type A<T>; }
struct S;
impl Tr for S { type A<'a, T> = &'a T; }
fn main() {}
