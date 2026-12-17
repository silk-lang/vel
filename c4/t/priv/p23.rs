mod m { pub struct S { a: i32 } impl S { pub fn new() -> Self { Self { a: 1 } } pub fn a(&self) -> i32 { let c = || self.a; c() } } } fn main() { println!("{}", m::S::new().a()); }
