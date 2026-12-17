use std::fmt::Debug;
use std::rc::Rc;
use std::sync::Arc;
trait Sh { fn area(&self) -> u128; }
impl Sh for u128 { fn area(&self) -> u128 { *self * 2 } }
impl Sh for u8 { fn area(&self) -> u128 { *self as u128 + 1 } }
impl Sh for (u16, u64) { fn area(&self) -> u128 { (self.0 as u64 + self.1) as u128 } }
struct H<T: ?Sized> { id: u8, body: T }
struct N<T: ?Sized> { k: u16, h: H<T> }
fn total(v: &[Box<H<dyn Sh>>]) -> u128 { v.iter().map(|h| h.id as u128 + h.body.area()).sum() }
fn main() {
    let v: Vec<Box<H<dyn Sh>>> = vec![Box::new(H { id: 1, body: 5u128 }), Box::new(H { id: 2, body: 7u8 }), Box::new(H { id: 3, body: (4u16, 9u64) })];
    println!("{}", total(&v));
    let n: &N<dyn Sh> = &N { k: 9, h: H { id: 4, body: 100u128 } };
    println!("{} {} {}", n.k, n.h.id, n.h.body.area());
    let r: Rc<H<dyn Debug>> = Rc::new(H { id: 5, body: [1u64, 2] });
    let a: Arc<H<dyn Debug + Send + Sync>> = Arc::new(H { id: 6, body: "x" });
    println!("{:?} {:?} {} {}", &r.body, &a.body, std::mem::size_of_val(&*r), std::mem::align_of_val(&*n));
}
