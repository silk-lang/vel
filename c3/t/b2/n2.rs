fn main() { let mut a = 1u8; let b = 2u8; let mut ra = &b; let mut rb = &a; std::mem::swap(&mut ra, &mut rb); a = 3; println!("{} {}", ra, a); }
