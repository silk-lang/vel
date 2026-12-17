struct M; impl<T> From<M> for T { fn from(_: M) -> T { loop {} } }
fn main() {}
