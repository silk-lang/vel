fn main() { println!("{:?}", (5..).map(|a| a * 2).take(2).collect::<Vec<_>>()); }
