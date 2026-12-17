mod a { pub trait Tr { fn m() -> i32 { 1 } } impl Tr for i32 { } }
fn main() { println!("{}", i32::m()); }
