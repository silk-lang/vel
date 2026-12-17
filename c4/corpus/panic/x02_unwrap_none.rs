fn main() { let o: Option<u8> = std::hint::black_box(None); println!("{}", o.unwrap()); }
