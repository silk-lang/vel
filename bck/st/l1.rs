fn main() { let s = String::from("a"); let r: &'static str = &s; println!("{}", r); }
