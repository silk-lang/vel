unsafe trait T<X> { fn f(&self, x: X) -> X { x } }
struct S;
unsafe impl<X> T<X> for S {}
fn main() { println!("{}", S.f(3)); }
