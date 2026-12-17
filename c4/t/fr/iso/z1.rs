fn main() { println!("{:?}", (0..5).zip(5..10).map(|(a, b)| a * b).collect::<Vec<_>>()); }
