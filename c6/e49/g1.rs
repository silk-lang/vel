trait H<const N: usize> { type W; }
struct S;
impl<const M: usize> H<M> for S { type W = [u8; M]; }
fn main() { let w: <S as H<2>>::W = [1, 2]; println!("{:?}", w); }
