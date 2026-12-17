fn main() { let mut x = 1u8; let mut v: Vec<&u8> = Vec::new(); let mut w: Vec<&u8> = vec![&x]; v.append(&mut w); x = 2; println!("{:?} {}", v, x); }
