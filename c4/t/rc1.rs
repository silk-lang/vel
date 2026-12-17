use std::cell::RefCell;
fn main() {
    let c = RefCell::new(1);
    let b = c.borrow_mut();
    let e = c.try_borrow().unwrap_err(); println!("[{}] [{:?}]", e, e);
    drop(b);
    let b2 = c.borrow();
    let e2 = c.try_borrow_mut().unwrap_err(); println!("[{}] [{:?}]", e2, e2);
    drop(b2);
    let _m = c.borrow_mut();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let _x = c.borrow(); }));
    println!("{}", r.is_err());
}
