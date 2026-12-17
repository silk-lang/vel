trait T<A> { const N: u32 = 3; }
struct X;
impl T<u8> for X {}
impl T<u16> for X { const N: u32 = 4; }
fn main() { println!("{} {}", <X as T<u8>>::N, <X as T<u16>>::N); }
