use std::rc::Rc;
async fn y() {}
async fn yrc() { let r = Rc::new(1); y().await; drop(r); }
fn req<F: Send>(_f: F) {}
fn main() {
    req(yrc());
    req::<Rc<i32>>(Rc::new(4));
}
