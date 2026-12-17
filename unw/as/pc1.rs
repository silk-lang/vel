use std::marker::PhantomData;
struct VT { f: fn(u32) -> u32, g: fn() -> &'static str }
fn add<W: Tr>(x: u32) -> u32 { x + W::N }
fn name<W: Tr>() -> &'static str { W::NAME }
trait Tr { const N: u32; const NAME: &'static str; }
struct A; struct B;
impl Tr for A { const N: u32 = 1; const NAME: &'static str = "A"; }
impl Tr for B { const N: u32 = 100; const NAME: &'static str = "B"; }
struct H<W>(PhantomData<W>);
impl<W: Tr> H<W> { const V: VT = VT { f: add::<W>, g: name::<W> }; }
fn get<W: Tr>() -> &'static VT { &H::<W>::V }
fn main() {
    let a = get::<A>(); let b = get::<B>();
    println!("{} {} {} {}", (a.f)(5), (a.g)(), (b.f)(5), (b.g)());
}
