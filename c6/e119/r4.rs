struct M<T>(T); impl<T> From<T> for M<T> { fn from(t: T) -> Self { M(t) } }
fn main() {}
