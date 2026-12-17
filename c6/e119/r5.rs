use std::fmt; impl<T> fmt::Display for &T { fn fmt(&self, _: &mut fmt::Formatter) -> fmt::Result { Ok(()) } }
fn main() {}
