use std::pin::Pin;
struct G<T> { v: Vec<T>, n: usize }
fn m<T: Unpin>(mut p: Pin<&mut G<T>>) -> usize { p.n += 1; p.v.clear(); let r = &mut p.n; *r += 1; p.n }
fn k(mut p: Pin<&mut G<u8>>) -> usize { p.n += 2; p.v.push(3); p.n + p.v.len() }
fn j<T>(p: Pin<&mut G<T>>) -> usize { p.n + p.v.len() }
fn main() {
  let mut g = G { v: vec![1u8], n: 1 };
  println!("{}", m(Pin::new(&mut g)));
  println!("{}", k(Pin::new(&mut g)));
  println!("{}", j(Pin::new(&mut g)));
  let mut b = Box::new(G { v: vec![1u8], n: 1 }); b.n = 7; b.v.push(2);
  let mut rc = std::rc::Rc::new(G { v: vec![1u8], n: 1 }); std::rc::Rc::get_mut(&mut rc).unwrap().n = 3;
  println!("{} {} {}", b.n, b.v.len(), rc.n);
}
