use std::ops::{Deref, DerefMut};
struct W<T>(T);
impl<T> Deref for W<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
impl<T> DerefMut for W<T> { fn deref_mut(&mut self) -> &mut T { &mut self.0 } }
struct S { n: u32, v: Vec<u32> }
fn g1<P: DerefMut<Target = S>>(p: P) -> u32 { p.n }
fn g2<P: DerefMut<Target = S>>(mut p: P) -> u32 { let x = p.n * 10; *p = S { n: x, v: vec![] }; p.n }
fn g3<P: DerefMut<Target = S>>(mut p: P) -> u32 { p.n = 7; p.n }
fn g4<P: Deref<Target = S>>(p: P) -> u32 { p.n + 1 }
fn g5<P: DerefMut<Target = u32>>(mut p: P) -> u32 { *p = *p * 10; *p }
fn main() {
  println!("{}", g1(W(S { n: 1, v: vec![] })));
  println!("{}", g2(W(S { n: 1, v: vec![] })));
  println!("{}", g3(W(S { n: 1, v: vec![] })));
  println!("{}", g4(W(S { n: 1, v: vec![] })));
  println!("{}", g5(W(3)));
}
