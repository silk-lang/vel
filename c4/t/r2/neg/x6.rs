enum E { V { a: u8 }, W(u8) }
impl E { fn f(&self) -> u8 { match self { Self::Z(q) => *q, _ => 0 } } }
fn main() { let _ = E::W(1).f(); }
