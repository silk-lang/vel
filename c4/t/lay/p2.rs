trait Tr { type A; fn mk(self) -> Self::A; }
impl Tr for u8 { type A = (usize, u8); fn mk(self) -> (usize, u8) { (1, self) } }
struct M<P: Tr> { m: P::A }
struct W<I> { i: I }
fn main() {
    let w = W { i: M::<u8> { m: 7u8.mk() } };
    let r = &w;
    println!("{}", r.i.m.1);
}
