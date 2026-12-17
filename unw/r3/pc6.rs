trait Tr { fn f(x: u32) -> u32; fn g(&self) -> u32 { 7 } }
struct A; struct B;
impl Tr for A { fn f(x: u32) -> u32 { x + 10 } }
impl Tr for B { fn f(x: u32) -> u32 { x + 20 } fn g(&self) -> u32 { 8 } }
struct H<W>(std::marker::PhantomData<W>);
impl<W: Tr> H<W> { const T: fn(u32) -> u32 = <W as Tr>::f; const M: fn(&W) -> u32 = W::g; }
fn main() { println!("{} {} {} {}", (H::<A>::T)(1), (H::<B>::T)(1), (H::<A>::M)(&A), (H::<B>::M)(&B)); }
