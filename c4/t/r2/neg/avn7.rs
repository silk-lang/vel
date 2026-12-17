enum E { V { a: u8 }, W(u8) }
type A = E;
fn main() { let w = A::V(1); let _ = w; }
