mod a { pub trait Tr { fn m(&self) -> i32 { 1 } } impl Tr for i32 { } }
fn main() { let f = 3i32.m; }
