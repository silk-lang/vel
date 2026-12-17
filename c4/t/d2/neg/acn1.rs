use std::fmt::Debug;
struct N;
fn main() { let b: &[&dyn Debug] = &[&1, &N]; let _ = b; }
