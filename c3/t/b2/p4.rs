use std::collections::HashMap;
use std::fmt;
fn f1(v: &mut Vec<u8>) { let x = 1; v.push(x); let r = &x; v.push(*r); }
fn f2<'a>(v: &mut Vec<&'a u8>, x: &'a u8) { let y = x; v.push(y); }
fn f3(v: &mut Vec<String>) { let s = String::from("s"); v.push(s.clone()); let t = &s; v.push(t.to_string()); }
fn f4<'a>(v: &mut Vec<&'a str>, s: &'a String) { v.push(s.as_str()); }
fn f5(m: &mut HashMap<String, u32>, k: &str) { m.insert(k.to_string(), 1); *m.entry(k.to_owned()).or_insert(0) += 1; }
struct W { v: Vec<u8> }
impl W { fn add(&mut self, x: &u8) { self.v.push(*x); let l = 3u8; self.v.push(l); } }
impl fmt::Display for W { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { let s = format!("{}", self.v.len()); f.write_str(&s)?; f.pad(&s)?; f.debug_list().entries(self.v.iter()).finish() } }
fn g<T: Clone>(out: &mut Vec<T>, src: &[T]) { let local = src.to_vec(); out.extend_from_slice(&local); }
fn h(out: &mut String, parts: &[&str]) { let tmp = parts.join(","); out.push_str(&tmp); let t2 = tmp.clone(); out.push_str(t2.as_str()); }
fn k<'a>(o: &mut Option<&'a str>, s: &'a str) { let mut it = s.split(' '); *o = it.next(); }
fn swap2<'a>(a: &mut &'a u8, b: &mut &'a u8) { std::mem::swap(a, b); }
fn main() {
    let mut v = vec![]; f1(&mut v); let x = 9u8; let mut v2 = vec![]; f2(&mut v2, &x);
    let mut v3 = vec![]; f3(&mut v3); let s = String::from("q"); let mut v4 = vec![]; f4(&mut v4, &s);
    let mut m = HashMap::new(); f5(&mut m, "k"); let mut w = W { v: vec![] }; w.add(&4);
    let mut out = vec![1u8]; g(&mut out, &[2u8, 3]); let mut o2 = String::new(); h(&mut o2, &["a", "b"]);
    let mut op = None; k(&mut op, "x y"); let (p, q) = (1u8, 2u8); let mut rp = &p; let mut rq = &q; swap2(&mut rp, &mut rq);
    println!("{:?} {:?} {:?} {:?} {} {} {:?} {} {:?} {} {}", v, v2, v3, v4, m["k"], w, out, o2, op, rp, rq);
}
