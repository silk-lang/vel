fn f(x: u8) -> u8 { match x { 0 => 1, _ => unreachable!("x was {}", x) } }
fn main() { println!("{}", f(0)); println!("{}", f(std::hint::black_box(5))); }
