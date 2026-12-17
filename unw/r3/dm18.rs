use std::rc::Rc;
fn main() { let r = Rc::new([1, 2]); let x = &mut r[0]; *x = 1; }
