fn main() { let mut x = 1u8; let mut v = None; { let r = &mut v; *r = Some(&x); } x = 2; println!("{:?} {}", v, x); }
