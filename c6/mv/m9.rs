fn f(c: bool) { let v: Vec<u8>; loop { if c { println!("{:?}", v); break; } v = vec![]; drop(v); } }
fn main() { f(true) }
