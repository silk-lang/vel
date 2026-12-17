mod a { pub struct T(pub(crate) i32); }
fn main() { let t = a::T(1); println!("{}", t.0); }
