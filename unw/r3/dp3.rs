use std::ops::{Deref, DerefMut};
struct W<T>(T);
impl<T> Deref for W<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
impl<T> DerefMut for W<T> { fn deref_mut(&mut self) -> &mut T { &mut self.0 } }
struct S { n: u32, v: Vec<u32> }
fn g<P: DerefMut<Target = S>>(mut p: P) -> u32 { *p = S { n: p.n * 10, v: vec![] }; p.n }
fn h(mut p: W<S>) -> u32 { *p = S { n: p.n * 10, v: vec![] }; p.n }
fn k(mut p: W<u32>) -> u32 { *p = *p * 10; *p }
fn main() {
  println!("{}", h(W(S { n: 2, v: vec![] })));
  println!("{}", k(W(3)));
  println!("{}", g(W(S { n: 1, v: vec![] })));
}
