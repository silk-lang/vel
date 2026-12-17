mod m { pub mod n { pub struct S { pub(super) a: i32 } } } fn g(s: &m::n::S) -> i32 { s.a } fn main() { let _ = g; }
