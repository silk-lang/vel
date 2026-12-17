fn f(c: bool) { let v: Vec<u8>; if c { v = vec![]; drop(v); } println!("{:?}", v); }
fn main() { f(true) }
