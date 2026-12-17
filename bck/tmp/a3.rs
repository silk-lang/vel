fn main() { let mut x = 1u8; let v = Box::new(&x); x = 2; println!("{:?} {}", v, x); }
