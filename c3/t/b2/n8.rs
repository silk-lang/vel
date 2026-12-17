fn main() { let mut x = 1u8; let mut v: Vec<&u8> = Vec::new(); v.insert(0, &x); x = 2; println!("{:?} {}", v, x); }
