use std::collections::HashMap;
struct S { m: HashMap<String, u8>, v: Vec<u8>, x: u8 }
fn pick<'a>(a: &'a u8, _b: &u8) -> &'a u8 { a }
impl S {
    fn get(&self, k: &str) -> Option<&u8> { self.m.get(k) }
    fn first(&self, _k: &u8) -> &u8 { &self.v[0] }
    fn via(&self, k: &u8) -> &u8 { pick(&self.x, k) }
    fn local(&self, k: &u8) -> &u8 { self.first(k) }
    fn idx(&self, i: &usize) -> &u8 { &self.v[*i] }
    fn mx<'b>(&self, a: &'b u8) -> &'b u8 { a }
    fn st(&self, a: &'static u8) -> &u8 { a }
    fn opt(&self, k: Option<&u8>) -> Option<&u8> { if k.is_some() { Some(&self.x) } else { None } }
}
fn two<'a>(x: &'a u8, f: &dyn Fn(&u8) -> u8) -> &'a u8 { let _ = f(x); x }
fn main() {
    let mut s = S { m: HashMap::new(), v: vec![1, 2], x: 3 };
    s.m.insert("a".into(), 7);
    let k = 0usize;
    println!("{:?} {} {} {} {} {} {:?} {}", s.get("a"), s.first(&1), s.via(&2), s.local(&3), s.idx(&k), s.mx(&4), s.opt(None), s.st(&5));
    println!("{}", two(&9, &|v| *v));
}
