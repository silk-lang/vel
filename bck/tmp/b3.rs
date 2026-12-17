fn main() { let mut h = 1u8; let k = 3u8; let mut hv = vec![&h]; hv = vec![&k]; h = 2; println!("{} {}", h, hv.len()); }
