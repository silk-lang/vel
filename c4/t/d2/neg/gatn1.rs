trait Tr { type A; }
struct S;
impl Tr for S { type A<'a> = &'a u8; }
fn main() {}
