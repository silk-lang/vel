fn a1(x: u32) -> u32 { x * 2 }
trait Tr { fn f(x: u32) -> u32; }
struct A;
impl Tr for A { fn f(x: u32) -> u32 { x + 10 } }
struct H<W>(std::marker::PhantomData<W>);
impl<W: Tr> H<W> { const T: fn(u32) -> u32 = <W as Tr>::f; }
const C: fn(u32) -> u32 = a1;
struct K;
impl K { const D: fn(u32) -> u32 = a1; }
fn main() { println!("{} {} {}", (C)(2), C(3), (K::D)(4)); println!("{}", { H::<A>::T }(2)); println!("{}", (H::<A>::T)(2)); }
