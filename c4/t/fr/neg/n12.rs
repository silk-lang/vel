fn main() { let x = 5; let y = &x; let z: u8 = *y; let w = x << &2u64; println!("{} {}", z, w + 1i64); }
