trait T { fn f(&self); }
struct S;
impl T for S { fn f<A>(&self) {} }
fn main() {}
