trait H<const N: usize> { type W; }
struct S;
impl H<2> for S { type W = [u8; 2]; }
fn main() { let w: <S as H<2>>::W = [1, 2]; println!("{:?}", w); }
