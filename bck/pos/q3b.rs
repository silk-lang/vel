fn main() { let mut y = 1u8; let mut w: Vec<&u8> = vec![&y]; y = 2; w = Vec::new(); println!("{} {}", y, w.len()); }
