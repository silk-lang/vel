trait Tr { fn f(x: u32) -> u32; }
struct A;
impl Tr for A { fn f(x: u32) -> u32 { x + 10 } }
struct H<W>(std::marker::PhantomData<W>);
impl<W: Tr> H<W> { const T: fn(u32) -> u32 = <W as Tr>::f; }
fn main() { let x: () = H::<A>::T; let y: () = (H::<A>::T)(2); }
