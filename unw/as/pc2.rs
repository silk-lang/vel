use std::marker::PhantomData;
trait Tr { const N: u32; }
struct A; struct B;
impl Tr for A { const N: u32 = 1; }
impl Tr for B { const N: u32 = 100; }
fn add<W: Tr>(x: u32) -> u32 { x + W::N }
struct H<W>(PhantomData<W>);
impl<W: Tr> H<W> { const V: u32 = W::N + 1; const F: fn(u32) -> u32 = add::<W>; const P: (u32, fn(u32) -> u32) = (W::N, add::<W>); }
fn get<W: Tr>() -> &'static u32 { &H::<W>::V }
fn getf<W: Tr>() -> &'static fn(u32) -> u32 { &H::<W>::F }
fn getp<W: Tr>() -> &'static (u32, fn(u32) -> u32) { &H::<W>::P }
fn main() {
    println!("{} {}", get::<A>(), get::<B>());
    println!("{} {}", (getf::<A>())(5), (getf::<B>())(5));
    println!("{} {}", (getp::<A>().1)(5), (getp::<B>().1)(5));
    println!("{} {}", getp::<A>().0, getp::<B>().0);
}
