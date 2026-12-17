fn main() { let v: Vec<u8> = vec![]; let i = std::hint::black_box(3); let _ = v[i]; }
