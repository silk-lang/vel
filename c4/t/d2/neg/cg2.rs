struct B<const N: usize>;
fn main() { let a = B::<4>; let b: B<3> = a; let _ = b; }
