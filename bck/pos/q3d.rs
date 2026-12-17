fn main() { let mut b = 1u8; let mut bx: Box<&u8> = Box::new(&b); b = 4; bx = Box::new(&9); println!("{} {}", b, bx); }
