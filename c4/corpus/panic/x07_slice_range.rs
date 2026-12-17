fn main() { let s = [1, 2, 3, 4]; let a = std::hint::black_box(3); let b = std::hint::black_box(1); println!("{:?}", &s[a..b]); }
