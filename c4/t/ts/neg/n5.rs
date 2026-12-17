mod a { pub trait Tr { fn m(&self) -> i32 { 1 } } impl Tr for i32 { } }
mod b { pub fn f() -> i32 { 1i32.m() } }
use a::Tr;
fn main() { println!("{}", b::f() + 2i32.m()); }
