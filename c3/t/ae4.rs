struct S<T>(T);
impl<T> S<T> { const C: () = panic!("never used"); const D: usize = [1, 2][std::mem::size_of::<T>()]; }
fn main() { println!("{}", S::<u8>::D); }
