fn main() { let mut x = 1u8; let mut o: Option<&u8> = None; let y = 0u8; let old = std::mem::replace(&mut o, Some(&x)); x = 2; println!("{:?} {:?} {} {}", o, old, x, y); }
