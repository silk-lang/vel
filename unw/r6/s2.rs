use std::rc::Rc;
async fn y() {}
fn req<F: Send>(_f: F) {}
fn main() {
    let r = Rc::new(1);
    req(async move { y().await; drop(r); });
}
