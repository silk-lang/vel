struct S<T>(T);
impl<T> S<T> { const C: usize = 10 / std::mem::size_of::<T>(); }
fn main() { println!("{}", S::<()>::C); }
