fn main() { let x: &'static i32 = &5; let y: &'static str = "lit"; let z: &'static [u8] = b"ab"; const K: i32 = 3; let w: &'static i32 = &K; println!("{} {} {:?} {}", x, y, z, w); }
