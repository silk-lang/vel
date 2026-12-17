fn main() { let mut v = vec![1]; v.push({ let r = &mut v; r.len() }); }
