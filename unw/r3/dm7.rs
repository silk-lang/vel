use std::cell::RefCell;
fn main() { let c = RefCell::new(1); *c.borrow() = 2; }
