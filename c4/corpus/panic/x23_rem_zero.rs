fn main() { let a = std::hint::black_box(5u64); let b = std::hint::black_box(0u64); println!("{}", a % b); }
