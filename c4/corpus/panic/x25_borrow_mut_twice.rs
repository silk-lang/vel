use std::cell::RefCell;
fn main() { let c = RefCell::new(1); let _a = c.borrow_mut(); let r = c.try_borrow(); println!("{}", r.is_err()); let _b = c.borrow_mut(); }
