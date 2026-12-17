enum E { V { a: u8 }, W(u8) } type A = E;
fn main() { let w = A::W(3); if let A::W(z) = w { println!("{z}"); } }
