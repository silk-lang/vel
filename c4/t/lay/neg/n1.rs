trait Tr { type A; }
impl Tr for u8 { type A = u32; }
struct M<P: Tr> { m: P::A }
struct W<I> { i: I }
fn main() {
    let w = W { i: M::<u8> { m: 1u64 } };
    let r = &w;
}
