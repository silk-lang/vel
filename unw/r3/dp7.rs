use std::ops::{Deref, DerefMut};
struct W<T>(T);
impl<T> Deref for W<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
impl<T> DerefMut for W<T> { fn deref_mut(&mut self) -> &mut T { &mut self.0 } }
fn main() {
  let mut w = W(vec![1, 2]); w[0] = 5; let x = &mut w[1]; *x += 1;
  let mut b = Box::new([1u8, 2]); b[1] = 9;
  let mut v = vec![vec![1u8]]; v[0][0] = 4; let r = &mut v; r[0].push(3);
  let mut a = [W(1u8)]; *a[0] = 7;
  let mut s = String::from("ab"); { let m: &mut str = &mut s[..]; m.len(); }
  println!("{:?} {:?} {:?} {} {}", *w, b, v, *a[0], s);
}
