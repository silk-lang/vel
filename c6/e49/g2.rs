trait G<P> { fn m<B>(&self, b: B) -> P; }
struct S;
impl<Q: Default> G<Q> for S { fn m<D>(&self, _b: D) -> Q { Q::default() } }
fn main() { println!("{}", <S as G<u32>>::m(&S, 'c')); }
