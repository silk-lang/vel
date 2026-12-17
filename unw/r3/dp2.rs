use std::cell::RefCell;
use std::ops::{Deref, DerefMut};
use std::pin::Pin;
struct W<T>(T);
impl<T> Deref for W<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
impl<T> DerefMut for W<T> { fn deref_mut(&mut self) -> &mut T { &mut self.0 } }
struct S { n: u32, v: Vec<u32> }
fn g<P: DerefMut<Target = S>>(mut p: P) -> u32 { p.n += 1; p.v.push(9); *p = S { n: p.n * 10, v: vec![] }; p.n }
fn h<T: Unpin + Default>(mut p: Pin<&mut T>) { *p = T::default(); }
fn main() {
  let c = RefCell::new(vec![1]);
  c.borrow_mut().push(2);
  *c.borrow_mut() = vec![3, 4];
  let mut w = W(S { n: 1, v: vec![] });
  w.n = 5; w.v.push(1); (*w).n += 1;
  let mut s = String::from("ab");
  { let ms: &mut str = &mut *s; println!("{}", ms.len()); }
  let mut b = Box::new(W(S { n: 0, v: vec![] }));
  b.n = 3; b.v.push(4);
  let mut x = 7u32; h(Pin::new(&mut x));
  let mut m = std::sync::Mutex::new(1); *m.lock().unwrap() += 1; *m.get_mut().unwrap() += 1;
  let mut vv = vec![W(1u8)]; *vv[0] = 3;
  println!("{:?} {} {} {} {} {} {} {} {}", c.borrow(), w.n, w.v.len(), s, b.n, b.v[0], x, m.lock().unwrap(), *vv[0]);
  println!("{}", g(W(S { n: 1, v: vec![] })));
  println!("{}", g(Box::new(S { n: 2, v: vec![] })));
}
