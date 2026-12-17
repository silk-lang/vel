use std::fmt::Display;
trait T {
    fn g(&self, x: impl Into<u32>) -> u32;
    fn h<A: Display>(&self, a: A, f: impl Fn(u32) -> u32) -> String { format!("{}:{}", a, f(self.g(1u8))) }
    fn k(x: impl Into<u64>, y: impl Into<u64>) -> u64 where Self: Sized { x.into() * 10 + y.into() }
}
struct S(u32);
impl T for S { fn g(&self, x: impl Into<u32>) -> u32 { x.into() + self.0 } }
struct W<X>(X);
impl<X: Clone + Into<u32>> T for W<X> {
    fn g(&self, x: impl Into<u32>) -> u32 { x.into() * self.0.clone().into() }
    fn h<A: Display>(&self, a: A, f: impl Fn(u32) -> u32) -> String { format!("W{}:{}", a, f(self.g(2u16))) }
}
trait G<P> { fn put(&mut self, p: P, extra: impl Iterator<Item = P>) -> usize; }
impl<P: Clone> G<P> for Vec<P> { fn put(&mut self, p: P, extra: impl Iterator<Item = P>) -> usize { self.push(p); self.extend(extra); self.len() } }
fn generic<X: T>(x: &X) -> u32 { x.g(7u8) + X::g(x, 1u16) }
fn main() {
    let s = S(3);
    println!("{} {} {}", s.g(4u8), T::g(&s, 5u16), <S as T>::g(&s, 6u32));
    println!("{}", s.h("x", |v| v * 2));
    println!("{}", S::k(1u8, 2u32));
    let w = W(5u8);
    println!("{} {} {}", w.g(3u8), w.h(9, |v| v + 1), generic(&w));
    println!("{}", generic(&s));
    let mut v: Vec<String> = Vec::new();
    println!("{} {:?}", v.put("a".to_string(), vec!["b".to_string(), "c".to_string()].into_iter()), v);
}
