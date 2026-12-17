use std::rc::Rc;
use std::sync::Arc;
use std::pin::Pin;
use std::fmt::Debug;
fn main() {
    let r: Rc<dyn Debug> = Rc::new(5u8);
    let a: Arc<dyn Debug + Send + Sync> = Arc::new("x");
    let p: Pin<Box<dyn Debug>> = Box::pin(1.5f64);
    let p2 = Box::pin([1, 2, 3]);
    let p3: Pin<Box<[i32]>> = p2;
    let s: Rc<[u8]> = Rc::new([1u8, 2]);
    println!("{:?} {:?} {:?} {:?} {:?}", r, a, p, p3, s);
}
