use std::collections::HashMap;
use std::fmt;
struct Doc<'a> { words: Vec<&'a str>, idx: HashMap<&'a str, Vec<usize>> }
impl<'a> Doc<'a> {
    fn add(&mut self, w: &'a str) { let n = self.words.len(); self.words.push(w); self.idx.entry(w).or_default().push(n); }
    fn note(&mut self, tag: &str) -> usize { tag.len() + self.words.len() }
}
impl<'a> fmt::Display for Doc<'a> { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { for w in &self.words { write!(f, "{} ", w)?; } Ok(()) } }
struct B { n: String }
impl B { fn name(&mut self, s: &str) -> &mut Self { self.n.push_str(s); self } }
fn gpush<T>(v: &mut Vec<T>, x: T) { v.push(x); }
fn gen<T: Clone>(v: &mut Vec<T>, x: &T) { v.push(x.clone()); }
fn main() {
    let text = String::from("a b a c");
    let mut d = Doc { words: Vec::new(), idx: HashMap::new() };
    for w in text.split(' ') { d.add(w); }
    let mut tag = String::from("t"); let k = d.note(&tag); tag.push('x');
    println!("{} {} {} {}", d, k, tag, d.idx.len());
    let mut b = B { n: String::new() }; let mut nm = String::from("q"); b.name(&nm).name("r"); nm.push('z'); println!("{} {}", b.n, nm);
    let mut v: Vec<u32> = Vec::new(); let mut y = 3u32; gpush(&mut v, y); y += 1; gen(&mut v, &y); y += 1; println!("{:?} {}", v, y);
    let mut v2: Vec<String> = Vec::new(); let mut s = String::from("s"); gen(&mut v2, &s); s.push('!'); println!("{:?} {}", v2, s);
    let mut v3 = vec![1, 2, 3]; let t = std::mem::take(&mut v3); v3.push(4); println!("{:?} {:?}", t, v3);
    let mut o = Some(1); let mut z = 5; let old = o.replace(z); z += 1; println!("{:?} {:?} {}", o, old, z);
    let mut x = 0u8; { let mut r = &mut x; let rr = &mut r; **rr = 5; } println!("{}", x);
    let mut ss = String::from("abc"); { let mut v4: Vec<&str> = Vec::new(); v4.push(ss.as_str()); drop(v4); } ss.push('d'); println!("{}", ss);
    let mut it = vec![1, 2, 3].into_iter(); let first: Vec<i32> = it.by_ref().take(1).collect(); let rest: Vec<i32> = it.collect(); println!("{:?} {:?}", first, rest);
    let mut sl = [3, 1, 2]; sl.swap(0, 2); let i = sl[0]; sl[1] = i; println!("{:?}", sl);
    let mut stat: Vec<&'static str> = Vec::new(); let mut loc = 1; stat.push("hi"); loc += 1; println!("{:?} {}", stat, loc);
    let mut m: HashMap<String, usize> = HashMap::new(); let mut key = String::from("k"); m.insert(key.clone(), 1); key.push('2'); *m.entry(key.clone()).or_insert(0) += 1; println!("{} {}", m.len(), key);
    let mut out = String::new(); let parts = vec![String::from("p"), String::from("q")]; for p in &parts { out.push_str(p); } let mut parts = parts; parts.clear(); println!("{} {:?}", out, parts);
    let mut a = vec![1u8]; let mut bb = vec![2u8]; a.append(&mut bb); bb.push(9); println!("{:?} {:?}", a, bb);
    let mut cache: Vec<(usize, String)> = Vec::new(); let mut key2 = String::from("x"); cache.push((key2.len(), key2.clone())); key2.push('y'); println!("{:?} {}", cache, key2);
}
