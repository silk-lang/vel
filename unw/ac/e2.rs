fn main() { let s = String::from("s"); let c = move || &s; println!("{}", c()); }
