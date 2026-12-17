fn f(x: u8) -> u8 { match x { 0..=254 => 1, S::T => 2, _ => 3 } }
struct S; impl S { const T: u8 = 1 / Self::Z; const Z: u8 = 0; }
fn main() { println!("{}", f(255)); }
