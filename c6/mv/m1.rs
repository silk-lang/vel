fn f(c: bool) { let v: Vec<u8>; for _ in 0..2 { if c { v = vec![]; drop(v); } else { println!("{:?}", v); } } }
fn main() { f(true) }
