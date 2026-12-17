struct S { v: Vec<usize>, w: Vec<usize> }
fn main() {
    let mut v = vec![1usize]; v.push(v.len());
    let r = &v[0]; v.push(*r);
    let x = &mut v; x.push(x.len());
    v.push({ let r = &v; r.len() });
    let mut s = S { v: vec![2], w: vec![3] }; s.v.push(s.v.len()); s.v.push(s.w[0]);
    let n = v.len(); v[n - 1] = 9; v.insert(0, v[0]);
    let mut st = String::from("a"); st.push_str(&st.clone()); st.insert(0, st.chars().next().unwrap());
    println!("{:?} {:?} {:?} {}", v, s.v, s.w, st);
}
