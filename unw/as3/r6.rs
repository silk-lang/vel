use std::ops::Deref;
use std::pin::Pin;
struct Wrap<P>(P);
impl<P: Deref> Deref for Wrap<P> { type Target = P::Target; fn deref(&self) -> &P::Target { &*self.0 } }
struct G<T> { v: Vec<T>, n: usize }
fn f<T: Clone>(w: Wrap<&G<T>>) -> (usize, usize) { (w.v.len(), w.n) }
fn g<T: Clone + Unpin>(mut p: Pin<Box<G<T>>>) -> usize { p.n += 1; p.v.len() + p.n }
fn h<T>(w: Wrap<Box<G<T>>>) -> usize { w.v.len() + w.n }
fn main() {
    let gg = G { v: vec![1u8, 2], n: 7 };
    println!("{:?}", f(Wrap(&gg)));
    println!("{}", g(Box::pin(G { v: vec![String::new()], n: 1 })));
    println!("{}", h(Wrap(Box::new(G { v: vec![1i64], n: 3 }))));
}
