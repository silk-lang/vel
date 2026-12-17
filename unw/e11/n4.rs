fn main() { let mut v = vec![1]; let c = || v.len(); v.push(2); c(); }
