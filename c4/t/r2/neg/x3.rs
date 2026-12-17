enum E { V { a: u8 }, W(u8) }
fn main() { let w = E::W(1); if let E::X { a } = w { let _ = a; } }
