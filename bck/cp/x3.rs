const N: i8 = -1;
fn f(x: i8) -> u8 { match x { i8::MIN..=-2 => 1, N => 2, 0..=i8::MAX => 3 } }
fn g(x: i8) -> u8 { match x { N => 1, -1 => 2, _ => 3 } }
fn main() { println!("{} {} {} {}", f(-5), f(-1), f(4), g(-1)); }
