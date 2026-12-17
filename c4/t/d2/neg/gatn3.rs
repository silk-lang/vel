trait Tr { type A<'a, T>; }
struct S;
impl Tr for S { type A<'a> = &'a u8; }
fn main() {}
