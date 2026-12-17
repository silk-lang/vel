fn f() { let v = vec![1u8]; for _ in 0..2 { drop(v); } }
fn main() { f() }
