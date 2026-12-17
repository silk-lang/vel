fn mk() -> &'static str { "x" }
fn main() { let s = String::from("a"); let mut v = Vec::new(); v.push(mk()); v.push(&s[..]); println!("{:?}", v); }
