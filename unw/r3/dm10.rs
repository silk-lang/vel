use std::pin::Pin;
fn main() { let mut x = 1; let p = Pin::new(&mut x); *p = 2; }
