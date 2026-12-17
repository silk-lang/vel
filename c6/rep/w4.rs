trait H<const N: usize> { fn n() -> usize; }
struct S;
impl<const M: usize> H<M> for S { fn n() -> usize { let a = [7u8; M]; a.len() } }
fn main() { println!("{:?}", <S as H<2>>::n()); }
