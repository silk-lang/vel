fn main() { let r = 5..10; let mut z = (0..5u8).zip(r); let (a, b) = z.next().unwrap(); println!("{} {}", a, b * 2); }
