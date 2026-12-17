fn main() { let y: u64 = 3; let x = std::hint::black_box(y).pow(3); let z: i32 = 2; println!("{} {}", x, z.pow(4) + 2i32.pow(2)); }
