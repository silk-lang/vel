fn main() { let a = std::hint::black_box(i64::MIN); let b = std::hint::black_box(-1i64); println!("{}", a / b); }
