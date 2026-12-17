struct NoEq(u8);
impl NoEq { const C: NoEq = NoEq(1); }
fn main() { match NoEq(1) { NoEq::C => {}, _ => {} } }
