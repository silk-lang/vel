struct B<T, const N: usize>(T);
fn main() { let v: Vec<B<u8, 1>> = vec![B::<u8, 2>(1)]; let _ = v; }
