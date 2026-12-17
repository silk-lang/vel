use std::rc::Rc;
struct B(u8);
impl B {
    fn bx(self: Box<Self>) -> u8 { self.0 }
    fn rc(self: Rc<Self>) -> u8 { self.0 + 1 }
    fn rrc(self: &Rc<Self>) -> u8 { self.0 + 2 }
}
fn main() { let b = Box::new(B(3)); println!("{}", b.bx()); let r = Rc::new(B(5)); println!("{}", r.rrc()); println!("{}", r.rc()); }
