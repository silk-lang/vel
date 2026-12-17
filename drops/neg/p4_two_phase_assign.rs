fn main() { let mut v = vec![String::from("a")]; let n = v.len(); v[n - 1] = String::from("b"); let s = &mut v; s[0] = String::from("c"); println!("{:?}", v); }
