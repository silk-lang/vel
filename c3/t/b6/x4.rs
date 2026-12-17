mod m { pub fn f(x: bool) -> u8 { match x { false => 1, super::S::T => 2 } } }
struct S; impl S { const T: bool = !false; }
fn main() { println!("{}", m::f(true)); }
