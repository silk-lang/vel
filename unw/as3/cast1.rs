use std::fmt::Debug;
use std::rc::Rc;
use std::pin::Pin;
fn main() {
    let a = Box::new(1u32) as Box<dyn Debug>;
    let b = Rc::new(2u8) as Rc<dyn Debug>;
    let c = Box::pin(3i64) as Pin<Box<dyn Debug>>;
    let d = Box::new([1, 2, 3]) as Box<[i32]>;
    let e = &[1u8, 2][..] as &[u8];
    println!("{:?} {:?} {:?} {:?} {:?}", a, b, c, d, e);
}
