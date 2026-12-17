struct M; impl<T> std::ops::Add<M> for Option<T> { type Output = u8; fn add(self, _: M) -> u8 { 0 } }
fn main() {}
