trait H<const N: usize> { fn n(&self) -> usize; }
struct S;
impl<const M: usize> H<M> for S { fn n(&self) -> usize { M } }
fn main() { println!("{}", <S as H<2>>::n(&S)); }
