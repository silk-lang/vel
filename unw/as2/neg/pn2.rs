use std::pin::Pin;
struct G<T> { v: Vec<T>, n: usize }
fn m<T>(p: Pin<&G<T>>) -> usize { p.n += 1; p.n }
fn main() {}
