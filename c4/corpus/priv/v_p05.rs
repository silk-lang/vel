mod m { pub struct S { a: i32 } pub mod n { pub fn f(s: &super::S) -> i32 { s.a } } pub fn mk() -> S { S { a: 4 } } } fn main() { println!("{}", m::n::f(&m::mk())); }
