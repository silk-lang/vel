mod a { pub struct T(i32); }
fn main() { let t: a::T = unsafe { std::mem::zeroed() }; let a::T { .. } = t; }
