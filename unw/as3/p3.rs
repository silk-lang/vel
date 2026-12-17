use std::rc::Rc;
struct R(u8);
impl R { fn consume(self: Box<Self>) -> u8 { self.0 } fn rc(self: Rc<Self>) -> u8 { self.0 + 1 } }
fn main() { let b = Box::new(R(5)); println!("{}", b.consume()); let r = Rc::new(R(1)); println!("{}", r.clone().rc()); }
