enum E { V { a: u8 }, W(u8) }
type A = E;
fn main() { let w = A::W(1); if let A::X(z) = w { let _ = z; } }
