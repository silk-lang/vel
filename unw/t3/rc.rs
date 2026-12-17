use std::cell::RefCell;
fn main() {
    let c = RefCell::new(1);
    let b = c.borrow_mut();
    println!("[{}] [{:?}]", c.try_borrow().unwrap_err(), c.try_borrow().unwrap_err());
    drop(b);
    let b = c.borrow();
    println!("[{}] [{:?}]", c.try_borrow_mut().unwrap_err(), c.try_borrow_mut().unwrap_err());
    drop(b);
}
