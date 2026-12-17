trait H<const N: usize> { type W; }
struct S;
impl<const M: usize> H<M> for S { type W = u8; }
fn main() { let w: <S as H<{ 2 }>>::W = 3; println!("{:?}", w); }
