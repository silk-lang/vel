fn main() { let mut v: Vec<&u8> = Vec::new(); { let x = 1u8; v.push(&x); } println!("{:?}", v); }
