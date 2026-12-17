fn main() { let mut v = vec![1]; let f = || v.len(); v.push(2); f(); }
