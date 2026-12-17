trait T { type X<A>; }
struct S;
impl T for S { type X = u8; }
fn main() {}
