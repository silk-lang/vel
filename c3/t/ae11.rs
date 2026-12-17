struct W<T>(T);
impl<T> W<T> { const N: usize = std::mem::size_of::<T>() * 3; const BAD: u8 = 255 + (std::mem::size_of::<T>() as u8); }
const fn sz<T>() -> usize { W::<T>::N + 1 }
static S: usize = sz::<u64>();
static B: u8 = W::<u16>::BAD;
fn main() { println!("{} {}", S, B); }
