enum E { V { a: u8 } }
type A = E;
fn main() { let v = A::V { a: 1 }; let A::V { a, c } = v; let _ = a; }
