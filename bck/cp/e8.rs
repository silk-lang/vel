trait Lim { const L: i32; fn cls(x: i32) -> u8 { match x { Self::L => 1, _ => 2 } } }
fn main() {}
