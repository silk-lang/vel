use std::cell::RefCell;
fn main() { let c = RefCell::new(vec![1]); let b = c.borrow(); println!("{}", b.len()); let mut m = c.borrow_mut(); m.push(2); }
