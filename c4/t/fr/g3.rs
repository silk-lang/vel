fn main() { let words = ["aa", "b"]; println!("{:?}", words.iter().max_by(|a, b| a.len().cmp(&b.len()))); }
