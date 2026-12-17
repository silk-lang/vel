mod m { pub struct S { a: i32 } impl S { pub fn new() -> S { S { a: 1 } } } } fn main() { let s = m::S::new(); let m::S { .. } = s; }
