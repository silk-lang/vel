fn main() { let mut out = vec![1]; let d = || out.len(); let n = d(); out.push(n); println!("{:?}", out); }
