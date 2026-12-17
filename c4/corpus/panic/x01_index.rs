fn main() { let v = vec![1, 2, 3]; let i = std::hint::black_box(7); println!("start"); println!("{}", v[i]); }
