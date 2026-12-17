use std::pin::Pin;
struct G<T> { v: Vec<T>, n: usize }
fn r<T: Unpin>(p: Pin<Box<G<T>>>) -> usize { p.n }
fn w<T: Unpin>(mut p: Pin<Box<G<T>>>) -> usize { p.n = 5; 0 }
fn m<T: Unpin>(mut p: Pin<&mut G<T>>) -> usize { p.n += 1; p.n }
fn main() {
    println!("{}", r(Box::pin(G { v: vec![1u8], n: 1 })));
    let mut gg = G { v: vec![1u8], n: 1 };
    println!("{}", m(Pin::new(&mut gg)));
    println!("{}", w(Box::pin(G { v: vec![1u8], n: 1 })));
}
