mod m { #[derive(Debug, Clone, Default, PartialEq)] pub struct S { a: i32 } } fn main() { let s = m::S::default(); println!("{:?} {}", s.clone(), s == s); }
