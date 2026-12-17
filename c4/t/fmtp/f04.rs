fn main() { let v = vec![1, 2]; println!("{:?} {}", v.iter().map(|x| x * 2).collect::<Vec<_>>(), v.len() as u8 + 1); }
