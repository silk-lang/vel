trait T { type X<A, const N: usize>; }
struct S;
impl T for S { type X<const N: usize, A> = [A; N]; }
fn main() {}
