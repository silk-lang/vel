fn f(c: bool) { let mut v = vec![1u8]; loop { if c { drop(v); } else { v = vec![]; } println!("{:?}", v); break; } }
fn main() { f(true) }
