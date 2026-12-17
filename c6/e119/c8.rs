trait L {} struct M; impl<T: std::fmt::Display> L for T {} impl L for Vec<M> {}
fn main() {}
