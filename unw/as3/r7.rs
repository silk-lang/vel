use std::pin::Pin;
struct G<T> { v: Vec<T>, n: usize }
fn g<T: Unpin>(mut p: Pin<Box<G<T>>>) -> usize { p.n += 1; p.n }
fn g2(mut p: Pin<Box<G<u8>>>) -> usize { p.n += 1; p.n }
fn main() {
    println!("{}", g2(Box::pin(G { v: vec![1u8], n: 1 })));
    println!("{}", g(Box::pin(G { v: vec![1u8], n: 1 })));
}
