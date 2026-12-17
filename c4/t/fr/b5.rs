fn main() { let a = String::new(); let s = String::from("x"); let f = |acc: String, s: String| acc + &s; println!("{}", f(a, s)); }
