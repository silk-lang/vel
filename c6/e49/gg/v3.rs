trait H<const N: usize> { type W; fn mk() -> Self::W; }
struct S;
impl<const M: usize> H<M> for S { type W = [u8; M]; fn mk() -> [u8; M] { [7; M] } }
fn main() { let w = <S as H<2>>::mk(); println!("{:?}", w); }
