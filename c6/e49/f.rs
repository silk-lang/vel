trait T { fn f<A, const N: usize>(&self); fn g<A, B>(&self); fn h(&self, a: impl Copy, b: impl Copy); }
struct S;
impl T for S { fn f(&self) {} fn g<A>(&self) {} fn h<X: Copy>(&self, a: X, b: impl Copy) {} }
fn main() {}
