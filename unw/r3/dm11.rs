use std::ops::DerefMut;
struct S { n: u32 }
fn g<P: DerefMut<Target = S>>(p: P) { p.n += 1; }
fn main() {}
