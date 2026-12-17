struct B<const N: usize>;
fn main() { let x: B<3> = 5; let y: () = B::<4>; }
