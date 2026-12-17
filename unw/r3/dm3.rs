use std::rc::Rc;
struct S { v: Vec<u8> }
fn main() { let mut r = Rc::new(S { v: vec![] }); r.v.push(1); }
