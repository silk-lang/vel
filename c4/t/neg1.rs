trait T { const N: i8 = -128; const M: i8 = -127; const K: i32 = -5; }
struct X; struct Y;
impl T for X {}
impl T for Y { const N: i8 = -128; }
const F: i8 = -128;
fn main() { println!("{} {} {} {} {}", X::N, X::M, X::K, Y::N, F); }
