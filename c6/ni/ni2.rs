trait T { const A: u32 = 3; const B: u32 = Self::A * 2; }
struct Z<Q>(Q);
impl<Q> T for Z<Q> { const A: u32 = 100; }
const C: u32 = <Z<u8> as T>::B;
fn g<U: T>() -> u32 { U::B }
fn main() { let a = [0u8; <Z<u16> as T>::B as usize]; println!("{} {} {}", C, g::<Z<i8>>(), a.len()); }
