use std::rc::Rc;
struct P { x: u8 }
fn main() { let r = Rc::new(P { x: 3 }); let b = Box::new(Box::new(P { x: 4 })); println!("{} {}", r.x, b.x); }
