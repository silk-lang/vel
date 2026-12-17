fn main() { let mut v = vec![1]; let r = &mut v; let c = || r.len(); r.push(1); c(); }
