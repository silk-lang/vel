use std::ops::{Deref, DerefMut};
struct Wrapper { inner: Vec<i32> }
impl Deref for Wrapper { type Target = Vec<i32>; fn deref(&self) -> &Vec<i32> { &self.inner } }
impl DerefMut for Wrapper { fn deref_mut(&mut self) -> &mut Vec<i32> { &mut self.inner } }
struct Name(String);
impl Deref for Name { type Target = String; fn deref(&self) -> &String { &self.0 } }
fn takes_str(s: &str) -> usize { s.len() }
fn takes_slice(s: &[i32]) -> i32 { s.iter().sum() }
fn main() {
    let mut w = Wrapper { inner: vec![3, 1, 2] };
    w.push(0); w.sort();
    println!("{:?} {} {}", *w, w.len(), takes_slice(&w));
    let n = Name("hello".to_string());
    println!("{} {} {}", takes_str(&n), n.to_uppercase(), n.starts_with("he"));
    let b = Box::new(Name("boxed".into()));
    println!("{}", takes_str(&b));
    let rc = std::rc::Rc::new(String::from("rc"));
    println!("{}", takes_str(&rc));
    let s = String::from("s"); let r = &&&s;
    println!("{} {}", r.len(), takes_str(r));
    let mut bx = Box::new(5); *bx += 1; println!("{}", bx);
    let v = vec![1, 2]; let bv = Box::new(v); println!("{}", bv.iter().count());
    let x = &mut String::from("m"); x.push('n'); println!("{}", x);
}
