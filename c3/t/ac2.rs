const fn sz<T>() -> usize { std::mem::size_of::<T>() }
const fn dbl<const N: usize>() -> usize { N * 2 }
struct P<T>(T);
impl<T> P<T> { const fn s() -> usize { std::mem::size_of::<T>() } }
const X: usize = sz::<u64>();
const Y: usize = dbl::<21>();
const Z: usize = P::<u16>::s();
fn main() { println!("{} {} {}", X, Y, Z); }
