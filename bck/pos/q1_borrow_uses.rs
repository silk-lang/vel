use std::collections::HashMap;
struct It<'a> { v: &'a [i32], i: usize }
impl<'a> Iterator for It<'a> { type Item = &'a i32; fn next(&mut self) -> Option<&'a i32> { let r = self.v.get(self.i); self.i += 1; r } }
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str { if a.len() > b.len() { a } else { b } }
fn main() {
    let mut v = vec![1, 2, 3];
    let mut it = It { v: &v, i: 0 };
    let a = it.next(); let b = (&mut it).next();
    println!("{:?} {:?}", a, b);
    v.push(4);
    let mut m: HashMap<&str, Vec<String>> = HashMap::new();
    let k = String::from("k");
    m.entry(&k).or_default().push("x".into());
    let e = m.get(k.as_str()).map(|x| x.len());
    println!("{:?}", e);
    let mut s = String::from("ab");
    let l = { let t = &s; longest(t, "c").len() };
    s.push('z');
    let mut opt = Some(&s);
    if let Some(r) = &opt { println!("{} {}", r, l); }
    opt = None;
    let _ = &opt;
    s.push('q');
    let mut cur: &str = &s;
    let rc = &cur;
    println!("{}", rc);
    cur = "other";
    println!("{} {}", cur, s);
    let mut arr = [String::new(), String::new()];
    let p = &mut arr;
    let q = &p;
    println!("{}", q.len());
    p[0] = String::from("x");
    println!("{:?}", arr);
}
