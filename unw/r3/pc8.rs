trait Tr { fn f(x: u32) -> u32; }
struct A;
impl Tr for A { fn f(x: u32) -> u32 { x + 10 } }
struct H<W>(std::marker::PhantomData<W>);
impl<W: Tr> H<W> { const T: fn(u32) -> u32 = W::f; }
fn main() { let t = H::<A>::T; println!("{}", t(1)); }
