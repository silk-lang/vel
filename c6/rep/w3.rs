trait H<const N: usize> { fn mk() -> [u8; N]; }
struct S;
impl<const M: usize> H<M> for S { fn mk() -> [u8; M] { [7; M] } }
fn main() { println!("{:?}", <S as H<2>>::mk()); }
