fn main() { let mut v = vec![1usize]; v.push(v.len()); let r = &v; v.push(r[0]); println!("{:?}", v); }
