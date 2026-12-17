fn main() { let mut a = 1u8; let b = 2u8; let c = 3u8; let mut p = (&a, &b); p.0 = &c; a = 3; println!("{:?} {}", p, a); }
