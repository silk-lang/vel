trait H<const N: usize> { type W; }
struct S;
impl<const M: usize> H<M> for S { type W = [u8; M]; }
fn f<const K: usize>(w: <S as H<K>>::W) -> usize { let _ = w; K }
fn main() { println!("{}", f::<2>([1, 2])); }
