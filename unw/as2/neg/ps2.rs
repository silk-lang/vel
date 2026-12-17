use std::rc::Rc;
struct R(u8);
impl R { fn rc(self: Rc<Self>) -> u8 { self.0 } }
fn main() { let b = Box::new(R(1)); let _ = b.rc(); }
