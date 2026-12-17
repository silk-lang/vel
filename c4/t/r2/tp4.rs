use std::collections::HashMap;
fn main() {
    let mut v = vec![1, 2];
    v.push(v.len());
    let r = &v;
    v.push(r[0] + r.len());
    let n = v.len() - 1;
    v[n] = 7;
    let mut m: HashMap<u32, usize> = HashMap::new();
    m.insert(1, m.len());
    let k = &m;
    m.insert(2, k.len());
    let s = String::from("ab");
    let mut t = String::new();
    let f = || s.len();
    t.push_str(&f().to_string());
    let mut w = vec![0usize];
    let g = |x: usize| x + w.len();
    w.push(g(3));
    println!("{:?} {:?} {} {:?}", v, { let mut e: Vec<_> = m.into_iter().collect(); e.sort(); e }, t, w);
}
