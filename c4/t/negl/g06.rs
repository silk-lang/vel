trait T { const N: i8 = -128; }
struct X; impl T for X {}
const fn f(x: i32) -> i32 { -x }
const G: i32 = f(-2147483647) ; const H: i32 = -0x8000_0000;
fn main() { println!("{} {} {}", X::N, G, H); match -128i8 { -128 => println!("min"), _ => {} } }
