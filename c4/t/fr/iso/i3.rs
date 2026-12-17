fn main() { let v = vec![1u64, 2, 3]; let m: u64 = v.iter().fold(1, |a, x| a * x); println!("{}", m); }
