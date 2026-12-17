fn main() { println!("{}", (1..=4).map(|x| x * x).rev().map(|x| x.to_string()).collect::<Vec<_>>().join(",")); }
