use std::rc::Rc;
async fn y() {}
fn req<F: Send>(_f: F) {}
fn main() {
    let r = Rc::new(1);
    req(Rc::new(2));
    req(async move { y().await; drop(r); });
    std::thread::spawn(move || { let q = Rc::new(3); drop(q); });
    let z = Rc::new(4);
    std::thread::spawn(move || { drop(z); });
}
