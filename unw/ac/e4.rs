fn main() { let b = Box::new(String::new()); let c = move || &*b; println!("{}", c()); }
