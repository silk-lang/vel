trait G<P> { type Y; type Z<A>; fn m<B>(&self, b: B) -> P; }
struct S;
impl<Q: Default> G<Q> for S { type Y = Q; type Z<C> = Option<C>; fn m<D>(&self, _b: D) -> Q { Q::default() } }
trait H<const N: usize> { type W; }
impl<const M: usize> H<M> for S { type W = [u8; M]; }
fn main() { let z: <S as G<u8>>::Z<i32> = Some(1); let w: <S as H<2>>::W = [1, 2]; let y: <S as G<u16>>::Y = 4; println!("{:?} {:?} {} {}", z, w, y, <S as G<u32>>::m(&S, 'c')); }
