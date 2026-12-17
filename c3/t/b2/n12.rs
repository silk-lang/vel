fn main() { let mut x = String::new(); let mut v: Vec<&String> = Vec::new(); v.push(&x); drop(x); println!("{:?}", v); }
