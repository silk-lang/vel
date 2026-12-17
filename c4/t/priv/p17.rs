mod m { pub struct T(i32, pub i32); pub fn mk() -> T { T(1, 2) } } fn main() { let t = m::mk(); println!("{}", t.1); }
