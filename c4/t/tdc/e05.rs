mod m { pub trait T { const N: i8 = -128; const U: u128 = u128::MAX; } }
use m::T;
struct X;
impl T for X {}
impl T for i32 {}
fn main() { println!("{} {} {}", X::N, <i32 as T>::U, X::N.wrapping_sub(1)); }
