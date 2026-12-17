fn f(x: u8) -> u8 { match x { 0..=254 => 1, S::T => 2 } }
struct S; impl S { const T: u8 = Self::U; const U: u8 = 255; }
fn main() { println!("{}", f(255)); }
