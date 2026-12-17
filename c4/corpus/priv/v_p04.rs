mod m { pub struct S { pub(crate) a: i32 } } fn main() { let s = m::S { a: 1 }; println!("{}", s.a); }
