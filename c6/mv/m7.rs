fn f() { let mut v = vec![1u8]; for i in 0..3 { if i == 1 { v = vec![2]; } drop(v); } }
fn main() { f() }
