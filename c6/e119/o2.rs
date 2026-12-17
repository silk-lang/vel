struct M; trait Fr<X> {} impl<T> From<M> for Vec<T> { fn from(_: M) -> Self { Vec::new() } }
fn main() {}
