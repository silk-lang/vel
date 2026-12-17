fn main() { let mut h = 1u8; let mut hv = vec![&h]; hv = Vec::new(); h = 2; println!("{} {}", h, hv.len()); }
