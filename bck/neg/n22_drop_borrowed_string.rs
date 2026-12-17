fn main() { let r; { let s = String::from("a"); r = &s; } println!("{}", r); }
