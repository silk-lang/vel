struct B<const N: usize>;
fn main() { let x = B::<4>; let _: () = x; }
