fn main() { let mut z = (0..5).zip(5..10); let p = z.next().unwrap(); println!("{}", p.0); }
