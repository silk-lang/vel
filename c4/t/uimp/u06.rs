use std::fmt;
struct S;
unsafe impl fmt::Display for S { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "s") } }
fn main() { println!("{}", S); }
