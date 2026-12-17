trait T { const N: u32 = 5; const A: u32 = 3; const B: u32 = Self::A * 2; }
struct X; struct Y; struct Z<Q>(Q);
impl T for X {}
impl T for Y { const N: u32 = 50; const A: u32 = 7; }
impl<Q> T for Z<Q> { const A: u32 = 100; }
trait G<P> { const V: u32 = 1; const W: u32 = Self::V + 10; }
impl G<u8> for X {}
impl G<u16> for X { const V: u32 = 2; }
const C1: u32 = X::N + Y::N;
const C2: u32 = <Y as T>::B + <X as T>::B;
const C3: u32 = <Z<u8> as T>::N;
const C4: u32 = <X as G<u8>>::W + <X as G<u16>>::W;
fn main() {
    let a = [0u8; X::N as usize];
    let b = [0u8; <Y as T>::B as usize];
    println!("{} {} {} {} {} {}", C1, C2, C3, C4, a.len(), b.len());
}
