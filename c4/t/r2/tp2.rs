fn main() { let mut out = vec![1]; let r = &out; out.push(r.len()); println!("{:?}", out); }
