fn main() { let s = String::new(); let f = move || s.len(); println!("{}", s.len()); f(); }
