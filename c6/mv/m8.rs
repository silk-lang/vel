struct S { a: Vec<u8>, b: Vec<u8> } fn f(s: S) { for _ in 0..2 { drop(s.a); } let _ = s.b; }
fn main() { f(S { a: vec![], b: vec![] }) }
