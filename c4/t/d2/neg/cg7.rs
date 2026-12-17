struct B<const N: usize>;
fn f(_: B<3>) {}
fn g() -> B<4> { B }
fn main() { f(g()); }
