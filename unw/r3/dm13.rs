use std::ops::Deref;
fn g<P: Deref<Target = Vec<u8>>>(mut p: P) { p.push(1); }
fn main() {}
