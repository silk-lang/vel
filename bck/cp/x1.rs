const T: u8 = 255;
const B: bool = true;
fn f(x: u8) -> u8 { match x { 0..=254 => 1, T => 2 } }
fn g(x: bool) -> u8 { match x { B => 1, false => 2 } }
fn main() { println!("{} {} {}", f(255), g(true), g(false)); }
