fn main() { let mut z = (0..5).map(|x| x).zip(5..10u8); let (a, b) = z.next().unwrap(); println!("{}", b * 2); }
