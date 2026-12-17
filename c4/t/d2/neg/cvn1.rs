mod a { pub struct T(i32); }
use a::T;
fn main() { let t = T(1); let _ = t; }
