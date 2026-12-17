fn main() { println!("{:?}", (0..5).zip(5..).map(|p| p.0 + 1).collect::<Vec<_>>()); }
