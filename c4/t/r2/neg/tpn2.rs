fn main() { let mut v = vec![1]; let r = &v[0]; v.push(*r); println!("{r}"); }
