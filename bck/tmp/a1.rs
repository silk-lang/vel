fn main() { let mut x = 1u8; let v = Some(&x); x = 2; println!("{:?} {}", v, x); }
