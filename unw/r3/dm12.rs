use std::rc::Rc;
fn main() { let mut r = Rc::new(vec![1]); let x = &mut r[0]; *x = 1; }
