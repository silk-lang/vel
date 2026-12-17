fn main() { let mut a = 1u8; let b = 2u8; let c = std::env::args().count() > 5; let mut x = &a; if c { x = &b; } a = 3; println!("{} {}", x, a); }
