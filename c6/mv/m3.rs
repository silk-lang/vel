fn f(v: Vec<u8>) { for _ in 0..2 { drop(v); } }
fn main() { f(vec![]) }
