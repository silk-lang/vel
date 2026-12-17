struct S { v: Vec<u8> }
fn main() { let s = S { v: vec![1] }; let r = &s; r.v[0] = 2; }
