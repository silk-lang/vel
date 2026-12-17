mod m { pub trait T { fn t(&self) -> i32 { 5 } } pub struct S; impl T for S {} } use m::T; fn main() { println!("{}", m::S.t()); }
