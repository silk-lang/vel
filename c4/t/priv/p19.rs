mod m { pub struct S; impl S { pub fn p(&self) -> i32 { self.q() } fn q(&self) -> i32 { 7 } } } fn main() { println!("{}", m::S.p()); }
