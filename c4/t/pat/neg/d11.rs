enum E { V { abc: u8, de: u8 } }
fn main() { match (E::V { abc: 1, de: 2 }) { E::V { abd, de } => { let _ = de; } } }
