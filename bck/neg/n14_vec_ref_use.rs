fn main() { let mut x = 1u8; let v: Vec<&u8> = vec![&x]; x = 2; println!("{:?} {}", v, x); }
