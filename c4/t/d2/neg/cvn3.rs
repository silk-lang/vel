mod a { pub mod b { pub struct Q(pub(super) i32); } }
fn main() { let _ = a::b::Q(1); }
