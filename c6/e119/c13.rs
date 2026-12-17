trait L<X> {} struct M; impl<T: From<M>> L<M> for T {} impl L<M> for u8 {}
fn main() {}
