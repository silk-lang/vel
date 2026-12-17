// accepted neighbors
use std::collections::HashMap;
use std::fmt;
struct P<'a> { s: &'a str }
impl<'a> P<'a> { fn set(&mut self, s: &'a str) { self.s = s; } fn feed(&mut self, d: &[u8]) -> usize { d.len() + self.s.len() } }
struct W(u32);
impl fmt::Display for W { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { let x = self.0 + 1; write!(f, "{}-{}", x, &x) } }
fn put<'a>(v: &mut Vec<&'a u8>, r: &'a u8) { v.push(r); }
fn other<'a, 'b>(v: &mut Vec<&'a u8>, r: &'b u8) -> u8 { v.len() as u8 + *r }
fn main() {
    let mut x = 1u8;
    { let mut v: Vec<&u8> = Vec::new(); v.push(&x); println!("{:?}", v); }
    x = 2;
    let mut v2: Vec<usize> = vec![1]; v2.push(v2.len());
    let mut arr = [1u8, 2]; let mut v3: Vec<u8> = Vec::new(); v3.extend_from_slice(&arr); arr[0] = 5; println!("{:?} {:?}", v3, arr);
    let mut s = String::from("a"); let t = String::from("b"); s.push_str(&t); let mut t = t; t.push('c'); println!("{} {}", s, t);
    let mut m: HashMap<u32, u32> = HashMap::new(); let k = 3u32; m.insert(k, 1); let mut k2 = k; k2 += 1; println!("{:?} {}", m.get(&k2), m.len());
    let mut y = 5u8; let mut v4: Vec<&u8> = Vec::new(); let z = other(&mut v4, &y); y = 7; v4.push(&x); println!("{} {} {:?}", z, y, v4);
    let mut buf = vec![1u8, 2]; let st = String::from("q"); let mut p = P { s: &st }; let n = p.feed(&buf); buf.push(3); println!("{} {:?}", n, buf);
    let s2 = String::from("zz"); p.set(&s2); println!("{}", p.s);
    let mut a = 1u8; let mut b = 2u8; { let mut ra = &a; let mut rb = &b; std::mem::swap(&mut ra, &mut rb); println!("{} {}", ra, rb); } a = 3; b = 4; println!("{} {}", a, b);
    let mut w = String::new(); use std::fmt::Write; let q = 9; write!(w, "{}", q).unwrap(); let q2 = q + 1; println!("{} {} {}", w, q2, W(4));
    let mut c = 1u8; { let mut v5 = Vec::new(); put(&mut v5, &c); println!("{:?}", v5); } c = 4; println!("{}", c);
    let mut o: Option<&u8> = None; let d = 3u8; { let r = &mut o; *r = Some(&d); } let mut e = 1u8; { let r = &mut o; *r = Some(&e); } println!("{:?}", o); e = 2; println!("{}", e);
    let mut vv = vec![1, 2, 3]; let first = vv[0]; vv.retain(|&q| q != first); println!("{:?}", vv);
    let mut it = vec![1, 2].into_iter(); let mut acc = 0; while let Some(i) = it.next() { acc += i; } println!("{}", acc);
    let mut ss: Vec<String> = Vec::new(); let tmp = String::from("x"); ss.push(tmp.clone()); drop(tmp); println!("{:?}", ss);
    let mut sl = [1u8, 2, 3]; let src = [4u8, 5, 6]; sl.copy_from_slice(&src); let mut src = src; src[0] = 0; println!("{:?} {:?}", sl, src);
}
