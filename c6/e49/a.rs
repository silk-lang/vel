trait T { fn f<A>(&self, a: A); }
struct S;
impl T for S { fn f(&self, a: u8) {} }
fn main() {}
