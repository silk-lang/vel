fn main() { let s = String::from("ab"); let v: Vec<&usize> = match (&s.len(),) { (a,) => vec![a] }; println!("{:?}", v); }
