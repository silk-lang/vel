trait Tr { fn f(x: u32) -> u32; }
struct A;
impl Tr for A { fn f(x: u32) -> u32 { x + 10 } }
struct H<W>(std::marker::PhantomData<W>);
impl<W: Tr> H<W> { const T: fn(u32) -> u32 = <W as Tr>::f; }
#[inline(never)] fn k() -> u32 { let t = H::<A>::T; t(2) }
fn main() { println!("{}", k()); }
