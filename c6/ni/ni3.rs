trait T { const A: u32; const B: u32 = Self::A * 2; }
struct Z<Q>(Q);
impl<Q> T for Z<Q> { const A: u32 = std::mem::size_of::<Q>() as u32; }
struct Y; impl T for Y { const A: u32 = 7; }
fn g<U: T>() -> u32 { U::B }
fn main() { println!("{} {} {} {}", <Z<u64> as T>::B, g::<Z<u16>>(), Y::B, g::<Y>()); }
