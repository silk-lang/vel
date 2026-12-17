fn f(c: bool) { for _ in 0..2 { let v: Vec<u8>; if c { v = vec![]; drop(v); } else { println!("{:?}", v); } } }
fn main() { f(true) }
