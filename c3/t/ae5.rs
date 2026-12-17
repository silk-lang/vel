struct S<T>(T);
impl<T> S<T> { const D: usize = [1, 2][std::mem::size_of::<T>()]; }
fn f<T>() -> usize { if false { S::<T>::D } else { 0 } }
fn main() { println!("{}", f::<u32>()); }
