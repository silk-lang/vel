fn main() { let mut z = std::iter::zip(0..5u8, 5..10u8); let (a, b) = z.next().unwrap(); println!("{}", b * 2); }
