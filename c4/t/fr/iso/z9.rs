fn main() { let mut z = (0..5).map(|x| x).zip(5..10); let (a, b) = z.next().unwrap(); println!("{}", a * b); }
