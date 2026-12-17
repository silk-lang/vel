fn main() { let mut z = (0..5u8).zip(5..10); let (a, b) = z.next().unwrap(); println!("{}", a + 1); println!("{}", b * 2); }
