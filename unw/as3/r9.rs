use std::pin::Pin;
struct G<T> { v: Vec<T>, n: usize }
fn a<T: Unpin>(mut p: Pin<Box<G<T>>>) -> usize { p.n += 1; 0 }
fn b<T: Unpin>(mut p: Pin<Box<G<T>>>) -> usize { p.n = 5; p.n }
fn main() {
    println!("{}", b(Box::pin(G { v: vec![1u8], n: 1 })));
    println!("{}", a(Box::pin(G { v: vec![1u8], n: 1 })));
}
