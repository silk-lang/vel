struct D<'a>(&'a String);
impl Drop for D<'_> { fn drop(&mut self) {} }
fn main() { let d; { let s = String::new(); d = D(&s); } }
