struct B<const N: usize>;
fn f(_: B<3>) {}
fn main() { let x: B<4> = B; f(x); }
