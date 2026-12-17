struct S<T>(T);
impl<T> S<T> { const D: usize = std::mem::size_of::<T>(); fn get() -> usize { Self::D } }
trait Tr { const N: usize; const M: usize = 7; }
impl<T> Tr for Vec<T> { const N: usize = 3 + std::mem::size_of::<T>(); }
fn g<T: Tr>() -> usize { T::N * 10 + T::M }
fn main() { println!("{} {} {}", S::<u32>::D, S::<u16>::get(), g::<Vec<u8>>()); }
