use std::rc::Rc;
async fn y() {}
async fn yrc() { let r = Rc::new(1); y().await; drop(r); }
fn req<F: Send>(_f: F) {}
struct G<T>(T);
impl<T> G<T> { fn need(&self, _x: u8) where T: Send {} }
fn two<A: Send, B: Send>(_a: A, _b: (u8, B)) {}
fn main() {
    req(yrc());
    G(Rc::new(1)).need(3);
    two(1, (2, Rc::new(3)));
    req::<Rc<i32>>(Rc::new(4));
    let c = |x: Rc<u8>| x;
    req(c);
}
