trait Tr { fn f(x: u32) -> u32; }
struct A;
impl Tr for A { fn f(x: u32) -> u32 { x + 10 } }
const T: fn(u32) -> u32 = <A as Tr>::f;
const U: fn(u32) -> u32 = A::f;
fn main() { println!("{} {}", T(1), U(2)); }
