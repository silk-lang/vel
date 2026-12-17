trait Tr { const N: u8; }
impl<T> Tr for Vec<T> { const N: u8 = 200 + std::mem::size_of::<T>() as u8 * 30; }
fn g<T: Tr>() -> u8 { T::N }
fn main() { println!("{}", g::<Vec<u8>>()); println!("{}", g::<Vec<u64>>()); }
