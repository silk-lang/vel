fn main() { println!("{}", (1..=4).map(|i| &i * 2).sum::<u32>()); }
