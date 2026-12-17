fn main() { let mut a = 1u8; let b = 2u8; let mut x = &a; let y = x; x = &b; a = 3; println!("{} {} {}", x, y, a); }
