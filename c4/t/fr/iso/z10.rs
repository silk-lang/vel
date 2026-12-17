fn main() { let mut z = (0..5).chain(5..10); let a = z.next().unwrap(); println!("{}", a * 2); }
