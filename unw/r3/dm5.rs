use std::pin::Pin;
struct G<T> { v: Vec<T>, n: usize }
fn m<T>(mut p: Pin<&mut G<T>>) { let r = &mut p.n; *r += 1; }
fn main() {}
