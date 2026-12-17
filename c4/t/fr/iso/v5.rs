fn main() { let mut z = (0..5u8).chain(5..10); println!("{}", z.next().unwrap() * 2); }
