mod m { pub struct S; impl S { pub(crate) fn p(&self) -> i32 { 7 } } } fn main() { println!("{}", m::S.p()); }
