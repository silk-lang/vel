fn need<T: Unpin>() {}
struct G<T> { v: Vec<T>, n: usize }
fn m<T>() { need::<G<T>>(); }
fn main() {}
