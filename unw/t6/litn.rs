// negative: a raw pointer is still not Send, an Rc is still not Send
use std::any::Any;
use std::rc::Rc;
fn main() {
    let a: Box<dyn Any + Send> = Box::new(Rc::new(1));
    let p = &1 as *const i32;
    let b: Box<dyn Any + Send> = Box::new(p);
}
