fn main() { let a = [1, 2, 3]; println!("{:?}", a.iter().rfold(0, |acc, x| acc * 10 + x)); }
