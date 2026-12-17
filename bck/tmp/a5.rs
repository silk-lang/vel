fn main() { let mut x = 1u8; let mut v = None; v = Some(&x); x = 2; println!("{:?} {}", v, x); }
