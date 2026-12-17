fn main() { let mut z = (0..5).skip(1); let a: i32 = z.next().unwrap(); println!("{}", a * 2); }
