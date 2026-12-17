fn main() { let mut s = String::from("a"); let r = &mut s; let r2 = &*r; *r = String::new(); println!("{}", r2); }
