fn f(c: bool) { let x: Vec<u8>; if c { drop(x); } }
fn main() { f(true) }
