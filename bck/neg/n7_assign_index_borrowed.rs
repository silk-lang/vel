fn main() { let mut v = vec![String::new()]; let r = &v[0]; v[0] = String::from("x"); println!("{}", r); }
