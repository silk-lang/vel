trait T { const A: u32 = 3; const B: u32 = Self::A * 2; }
struct Z<Q>(Q);
impl<Q> T for Z<Q> { const A: u32 = 100; }
fn main() { println!("{}", <Z<u8> as T>::B); }
