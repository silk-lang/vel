use std::rc::Rc;
use std::fmt::Debug;
fn main() {
    let a = Rc::new(Rc::new(5));
    let b: Rc<Rc<dyn Debug>> = a;
    let c = Box::new(Rc::new(5));
    let d: Box<Rc<dyn Debug>> = c;
    let e = std::pin::Pin::new(Box::new(1u8));
    let f: std::pin::Pin<Box<dyn Send + Sync + Debug>> = e;
    let g = Rc::new(std::cell::Cell::new(1));
    let h: Rc<dyn Sync> = g;
}
