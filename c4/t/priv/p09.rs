mod m { pub struct S { a: i32, pub b: i32 } pub fn mk() -> S { S { a: 1, b: 2 } } } fn main() { let m::S { b, .. } = m::mk(); println!("{b}"); }
