fn main() { let mut x = 1u8; let mut v: Vec<&u8> = Vec::new(); v.push(&x); x = 2; println!("{:?} {}", v, x); }
