fn main() { let mut z = (0..5u8).zip(5..10u8); let (a, b) = z.next().unwrap(); println!("{}", a * b); }
