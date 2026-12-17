struct B<const N: usize>;
fn f(_: B<3>) {}
fn main() { f(B::<4>); }
