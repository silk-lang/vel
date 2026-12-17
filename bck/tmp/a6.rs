fn main() { let mut x = 1u8; let mut v = (None, 1); v.0 = Some(&x); x = 2; println!("{:?} {}", v, x); }
