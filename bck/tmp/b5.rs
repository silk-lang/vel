fn main() { let mut a = 1u8; let b = 2u8; let mut x = Some(&a); println!("{:?}", x); x = Some(&b); a = 3; println!("{:?} {}", x, a); }
