fn main() { let strs = vec![String::from("a"), String::from("b")]; let j = strs.into_iter().fold(String::new(), |acc, s| acc + &s); println!("{}", j); }
