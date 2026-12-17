fn main() { let mut v = vec![1]; let mut c = || v.push(2); v.push(v.len()); c(); }
