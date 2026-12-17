fn main() { let mut x = 1u8; let mut v: Vec<&u8> = Vec::new(); v.push(&x); let mut x2 = &mut x; *x2 = 3; println!("{:?}", v); }
