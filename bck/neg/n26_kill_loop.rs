fn main() { let mut a = 1u8; let b = 2u8; let mut x = &b; for i in 0..3 { if i == 1 { a = 3; } println!("{}", x); x = &a; } }
