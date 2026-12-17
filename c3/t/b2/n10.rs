fn main() { let mut x = 1u8; let mut o: Option<&u8> = None; o.get_or_insert(&x); x = 2; println!("{:?} {}", o, x); }
