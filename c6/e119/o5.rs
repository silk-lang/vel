struct M; impl<T> From<T> for Vec<M> { fn from(_: T) -> Self { Vec::new() } }
fn main() {}
