trait T { fn f(&self, x: impl Copy); }
struct S;
impl T for S { fn f<A: Copy>(&self, x: A) {} }
fn main() {}
