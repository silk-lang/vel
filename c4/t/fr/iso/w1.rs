fn main() { let mut z = (0..5u8).zip(vec![1, 2]); let (a, b) = z.next().unwrap(); println!("{} {}", a, b * 2); }
