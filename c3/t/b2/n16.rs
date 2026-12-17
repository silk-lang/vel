fn main() { let mut x = 1u8; let mut a: [&u8; 1] = [&0]; let src = [&x]; a.copy_from_slice(&src); x = 2; println!("{:?} {}", a, x); }
