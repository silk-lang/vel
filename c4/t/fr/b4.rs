fn main() { let v = vec![String::from("a")]; let j = v.into_iter().fold(String::new(), |acc, s| acc + &s); println!("{}", j); }
