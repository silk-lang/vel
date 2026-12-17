use std::rc::Rc;
use std::cell::RefCell;
#[derive(Debug)]
struct Account { bal: i64, log: Vec<String> }
fn transfer(a: &Rc<RefCell<Account>>, b: &Rc<RefCell<Account>>, amt: i64) -> Result<(), String> {
    if a.borrow().bal < amt { return Err(format!("insufficient: {} < {}", a.borrow().bal, amt)); }
    a.borrow_mut().bal -= amt; b.borrow_mut().bal += amt;
    a.borrow_mut().log.push(format!("-{amt}")); b.borrow_mut().log.push(format!("+{amt}"));
    Ok(())
}
fn main() {
    let a = Rc::new(RefCell::new(Account { bal: 100, log: vec![] }));
    let b = Rc::new(RefCell::new(Account { bal: 0, log: vec![] }));
    println!("{:?}", transfer(&a, &b, 30));
    println!("{:?}", transfer(&b, &a, 50));
    println!("{:?}", transfer(&a, &b, 70));
    println!("{:?} {:?}", a.borrow(), b);
    let r = a.try_borrow_mut(); println!("{}", r.is_ok()); drop(r);
    let cell = RefCell::new(String::from("x"));
    { let mut w = cell.borrow_mut(); w.push('y'); }
    println!("{}", cell.into_inner());
    let c2 = RefCell::new(5); let old = c2.replace_with(|&mut v| v * 3); println!("{} {}", old, c2.borrow());
    let c3 = RefCell::new(vec![1, 2, 3]);
    let first = std::cell::Ref::map(c3.borrow(), |v| &v[0]); println!("{}", *first);
}
