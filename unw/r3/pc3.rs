trait Tr { const N: u32; }
struct A; struct B;
impl Tr for A { const N: u32 = 1; }
impl Tr for B { const N: u32 = 100; }
fn add<W: Tr>(x: u32) -> u32 { x + W::N }
struct H<W>(std::marker::PhantomData<W>);
impl<W: Tr> H<W> { const F: fn(u32) -> u32 = add::<W>; }
fn getf<W: Tr>() -> &'static fn(u32) -> u32 { &H::<W>::F }
fn valf<W: Tr>() -> fn(u32) -> u32 { H::<W>::F }
fn main() {
    println!("{} {}", (valf::<A>())(5), (valf::<B>())(5));
    println!("{} {}", (getf::<A>())(5), (getf::<B>())(5));
}
