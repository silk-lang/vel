mod a { pub struct T(i32); pub fn mk() -> T { T(1) } }
fn main() { let a::T(x) = a::mk(); let _ = x; }
