struct M; impl<T> From<Vec<T>> for M { fn from(_: Vec<T>) -> Self { M } }
fn main() {}
