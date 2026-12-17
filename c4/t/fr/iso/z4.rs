fn main() { let v = vec![1, 2]; println!("{:?}", v.iter().zip(5..).map(|(a, b)| a * b).collect::<Vec<_>>()); }
