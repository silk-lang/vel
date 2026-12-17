trait Tr { fn f(x: u32) -> u32; }
struct A; struct B;
impl Tr for A { fn f(x: u32) -> u32 { x + 10 } }
impl Tr for B { fn f(x: u32) -> u32 { x + 20 } }
struct H<W>(std::marker::PhantomData<W>);
impl<W: Tr> H<W> { const T: fn(u32) -> u32 = <W as Tr>::f; }
fn main() { let t = H::<A>::T; let u = H::<B>::T; println!("{} {}", t(1), u(1)); println!("{}", (H::<A>::T)(2)); }
