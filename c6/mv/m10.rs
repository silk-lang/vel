fn f(c: bool) { let mut v: Vec<u8> = vec![]; loop { if c { println!("{:?}", v); break; } drop(v); if c { v = vec![]; } } }
fn main() { f(true) }
