fn main() { let a: u64 = 3; println!("{}", a.pow(4)); println!("{}", 2i32.pow(3)); let b = std::hint::black_box(5u8); println!("{}", b.wrapping_add(1)); }
