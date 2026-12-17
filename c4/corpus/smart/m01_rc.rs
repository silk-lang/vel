use std::rc::{Rc, Weak};
use std::cell::{RefCell, Cell};
struct Node { val: i32, children: RefCell<Vec<Rc<Node>>>, parent: RefCell<Weak<Node>> }
impl Drop for Node { fn drop(&mut self) { println!("drop node {}", self.val); } }
fn main() {
    let leaf = Rc::new(Node { val: 3, children: RefCell::new(vec![]), parent: RefCell::new(Weak::new()) });
    println!("leaf strong={} weak={}", Rc::strong_count(&leaf), Rc::weak_count(&leaf));
    {
        let branch = Rc::new(Node { val: 5, children: RefCell::new(vec![Rc::clone(&leaf)]), parent: RefCell::new(Weak::new()) });
        *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
        println!("branch strong={} weak={}", Rc::strong_count(&branch), Rc::weak_count(&branch));
        println!("leaf parent = {:?}", leaf.parent.borrow().upgrade().map(|p| p.val));
        println!("leaf strong={} weak={}", Rc::strong_count(&leaf), Rc::weak_count(&leaf));
    }
    println!("leaf parent = {:?}", leaf.parent.borrow().upgrade().map(|p| p.val));
    println!("leaf strong={}", Rc::strong_count(&leaf));
    let c = Cell::new(5); c.set(c.get() * 2); let old = c.replace(1); println!("{} {}", old, c.get());
    let shared = Rc::new(RefCell::new(vec![1]));
    let s2 = Rc::clone(&shared);
    s2.borrow_mut().push(2);
    { let b1 = shared.borrow(); let b2 = shared.borrow(); println!("{} {}", b1.len(), b2.len()); }
    println!("{:?} {}", shared.borrow(), Rc::ptr_eq(&shared, &s2));
    let r = Rc::new(String::from("x"));
    let r2 = r.clone();
    println!("{:?}", Rc::try_unwrap(r).is_err());
    drop(r2);
    let u = Rc::new(7); println!("{:?}", Rc::try_unwrap(u));
    let mut m = Rc::new(10); *Rc::make_mut(&mut m) += 1; println!("{}", m);
    let m2 = m.clone(); *Rc::make_mut(&mut m) += 1; println!("{} {}", m, m2);
    println!("{:?}", Rc::get_mut(&mut m));
    let w: Weak<i32> = Weak::new(); println!("{:?}", w.upgrade());
    println!("end");
}
