use std::fmt::Debug;
use std::rc::Rc;
fn main() {
    let a = Box::new(1u32) as Box<dyn Debug>;
    let x = Rc::new(String::from("s"));
    let b = x.clone() as Rc<dyn Debug>;
    let c = Box::new(5u8) as Box<u8>;
    println!("{:?} {:?} {:?} {}", a, b, c, Rc::strong_count(&x));
}
