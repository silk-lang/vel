mod m { pub struct S { a: i32 } pub fn mk() -> S { S { a: 1 } } } fn main() { let s = m::mk(); println!("{}", s.a); }
