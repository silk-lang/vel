fn f(x: u8) -> u8 { match x { 0..=254 => 1, C => 2 } }
const C: u8 = 255 + D;
const D: u8 = 1;
fn main() { println!("{}", f(255)); }
