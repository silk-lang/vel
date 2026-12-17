fn main() { let c = vec![1, 5, 2]; println!("{:?}", c.iter().copied().reduce(|a, b| a.max(b))); }
