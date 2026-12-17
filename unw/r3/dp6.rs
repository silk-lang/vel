use std::ops::{Deref, DerefMut};
struct W<T>(T);
impl<T> Deref for W<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
impl<T> DerefMut for W<T> { fn deref_mut(&mut self) -> &mut T { &mut self.0 } }
struct S<T> { n: u32, v: Vec<T> }
struct Two { a: (u8, u64), s: S<u16> }
fn t1<P: Deref<Target = Two>>(p: &P) -> u64 { p.a.1 + p.s.n as u64 + p.s.v.len() as u64 }
fn t2<T: Clone, P: DerefMut<Target = S<T>>>(mut p: P, x: T) -> usize { p.v.push(x.clone()); p.n += 1; p.v.len() + p.n as usize }
fn t3<P: Deref<Target = (u32, String)>>(p: P) -> usize { p.0 as usize + p.1.len() }
fn t4<Q: Deref<Target = W<S<u8>>>>(q: Q) -> u32 { q.n }
fn t5<P: Deref<Target = Vec<u8>>>(p: P) -> usize { p.len() + p[0] as usize }
fn main() {
  let two = Two { a: (1, 40), s: S { n: 2, v: vec![1, 2, 3] } };
  println!("{}", t1(&W(two)));
  println!("{}", t2(W(S { n: 5, v: vec![1u8] }), 7));
  println!("{}", t2(Box::new(S { n: 5, v: vec![String::new()] }), String::from("x")));
  println!("{}", t3(W((3, String::from("abcd")))));
  println!("{}", t4(Box::new(W(S { n: 9, v: vec![] }))));
  println!("{}", t5(W(vec![4u8])));
}
