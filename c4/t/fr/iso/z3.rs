fn main() { println!("{:?}", (0..5u32).zip(5..).map(|(a, b)| a * b).collect::<Vec<_>>()); }
