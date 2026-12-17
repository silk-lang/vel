struct B<T>(T);
impl<T: Clone> B<T> { fn it(&self) -> impl Iterator<Item = T> + '_ { std::iter::once(self.0.clone()) } }
fn main() { let b = B(1u8); let _n = b.it().len(); }
