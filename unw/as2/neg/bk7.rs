fn main() { let s = String::from("a"); let f = async move { s.len() }; println!("{}", s); let _ = f; }
