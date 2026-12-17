mod m { pub mod n { pub struct S { pub(super) a: i32 } } pub fn f(s: &n::S) -> i32 { s.a } } fn main() { let _ = m::f; }
