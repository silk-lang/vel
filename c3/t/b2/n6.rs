fn main() { let mut a = [1u8, 2]; let mut v: Vec<&u8> = Vec::new(); let w = vec![&a[0]]; v.extend_from_slice(&w); a[0] = 3; println!("{:?}", v); }
