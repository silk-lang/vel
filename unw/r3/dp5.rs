use std::ops::Deref;
struct W<T>(T);
impl<T> Deref for W<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
struct S { n: u32, v: Vec<u32> }
fn g1<P: Deref<Target = S>>(p: P) -> u32 { p.n }
fn main() { println!("{}", g1(W(S { n: 1, v: vec![] }))); }
