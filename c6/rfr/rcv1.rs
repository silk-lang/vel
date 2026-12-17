use std::rc::Rc;
use std::pin::Pin;
struct B(u8);
impl B {
    fn rb(self: &Box<Self>) -> u8 { self.0 }
    fn mb(self: &mut Box<Self>) { self.0 += 1; }
    fn rrc(self: &Rc<Self>) -> usize { Rc::strong_count(self) + self.0 as usize }
    fn pm(self: Pin<&mut Self>) -> u8 { self.0 * 2 }
    fn plain(&self) -> u8 { self.0 + 100 }
}
fn main() {
    let mut b = Box::new(B(3));
    b.mb();
    let rb = &b;
    println!("{} {} {}", b.rb(), rb.rb(), b.plain());
    let r = Rc::new(B(5)); let r2 = r.clone();
    println!("{} {}", r.rrc(), (&r2).rrc());
    let mut x = B(4);
    println!("{}", Pin::new(&mut x).pm());
}
