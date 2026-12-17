fn main() { let r; { let t = String::from("x"); r = &t; } println!("{}", r); }
