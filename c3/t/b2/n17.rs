fn main() { let mut x = 1u8; let mut o: Option<&u8> = None; { let r: &mut Option<&u8> = &mut o; let r2 = r; *r2 = Some(&x); } x = 2; println!("{:?} {}", o, x); }
