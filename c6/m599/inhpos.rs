use std::collections::{HashMap, BTreeMap, BinaryHeap, HashSet};
use std::fmt::Display;
struct W<T: ?Sized>(Box<T>);
impl<T: Display + ?Sized> W<T> { fn show(&self) -> String { format!("<{}>", self.0) } }
impl W<Vec<u8>> { fn show2(&self) -> usize { self.0.len() } }
struct P<A, B>(A, B);
impl<A: Clone, B> P<A, B> where B: Iterator<Item = u8> { fn sum(self) -> u32 { self.1.map(|x| x as u32).sum() } }
impl<A: Copy + Into<u64>, B> P<A, B> { fn first(&self) -> u64 { self.0.into() } }
trait Tr { type O; fn o(&self) -> Self::O; }
impl Tr for u8 { type O = u16; fn o(&self) -> u16 { *self as u16 * 2 } }
struct Q<T>(T);
impl<T: Tr<O = u16>> Q<T> { fn go(&self) -> u16 { self.0.o() + 1 } }
fn gen<T: Display + Clone>(t: T) -> String { W(Box::new(t)).show() }
fn main() {
    let mut m = HashMap::new(); m.insert(1, "a"); m.insert(2, "b");
    let mut b = BTreeMap::new(); b.insert("k", 3); 
    let mut h = BinaryHeap::new(); h.push(3); h.push(9); h.push(1);
    let mut s = HashSet::new(); s.insert(vec![1u8]);
    println!("{} {:?} {:?} {}", m.len(), b.get("k"), h.peek(), s.contains(&vec![1u8]));
    let w: W<str> = W("hi".into());
    println!("{} {} {}", w.show(), W(Box::new(vec![1u8, 2])).show2(), W(Box::new(5)).show());
    println!("{} {}", P(1u8, vec![1u8, 2, 3].into_iter()).sum(), P(7u32, 0).first());
    println!("{} {}", Q(4u8).go(), gen(3.5));
    let v: Vec<_> = Vec::new(); let mut v2 = v.clone(); v2.push(1i64); v2.sort(); v2.dedup();
    let o = Some(3).as_ref().copied(); let r: Result<i32, String> = Ok(2);
    println!("{:?} {:?} {:?}", v2, o, r.as_ref().ok());
}
