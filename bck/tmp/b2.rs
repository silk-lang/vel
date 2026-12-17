fn main() { let mut h = 1u8; let mut hv = Some(&h); hv = None; h = 2; println!("{} {:?}", h, hv); }
