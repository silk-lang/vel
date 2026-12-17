enum E { V { a: u8 } }
type A = E;
fn main() { let _ = A::V { b: 1 }; }
