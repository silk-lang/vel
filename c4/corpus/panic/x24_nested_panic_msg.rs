fn main() { let v: Vec<String> = vec!["a".into()]; let s: &String = v.get(5).unwrap_or_else(|| panic!("no item at {}: len {}", 5, v.len())); println!("{s}"); }
