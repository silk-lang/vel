struct M; impl<T> std::ops::Add<T> for Box<M> { type Output = u8; fn add(self, _: T) -> u8 { 0 } }
fn main() {}
