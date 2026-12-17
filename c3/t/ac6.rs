struct W<T>(T);
impl<T> W<T> { const N: usize = std::mem::size_of::<T>() * 3; }
const fn sz<T>() -> usize { W::<T>::N + 1 }
static S: usize = sz::<u64>();
static S2: [usize; 2] = [sz::<u8>(), W::<u32>::N];
fn main() { println!("{} {:?}", S, S2); }
