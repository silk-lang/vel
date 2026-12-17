use std::rc::Rc;
struct S { n: usize }
fn main() { let mut r = Rc::new(S { n: 0 }); r.n = 1; }
