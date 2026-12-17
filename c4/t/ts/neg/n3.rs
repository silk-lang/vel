mod a { pub trait Tr { fn m(&self) -> i32 { 1 } } impl Tr for i32 { } pub fn mk() -> impl Tr { 5i32 } }
fn main() { println!("{}", a::mk().m()); }
