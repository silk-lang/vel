fn main() { let mut out = vec![1]; let d = || out.len(); out.push(d()); println!("{:?}", out); }
