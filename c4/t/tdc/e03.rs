trait T { const N: usize = 3; fn arr() -> Vec<u8> { vec![0; Self::N] } }
struct X; struct Y;
impl T for X {}
impl T for Y { const N: usize = 5; }
fn main() { println!("{} {}", X::arr().len(), Y::arr().len()); }
