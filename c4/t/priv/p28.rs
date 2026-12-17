mod m { pub struct S { a: i32 } } fn f(s: m::S) -> i32 { let m::S { a } = s; a } fn main() { let _ = f; }
