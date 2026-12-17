trait T { fn f<const N: usize>(&self); }
struct S;
impl T for S { fn f<A>(&self) {} }
fn main() {}
