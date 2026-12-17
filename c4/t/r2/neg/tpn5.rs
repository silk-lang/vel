fn main() { let mut v = vec![1]; let d = || v.len(); v.push(d()); d(); }
