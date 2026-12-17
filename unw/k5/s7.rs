use std::rc::Rc;
async fn y() {}
fn req<F: Send>(_f: F) {}
fn main() {
    req(async { let r = Rc::new(1); y().await; drop(r); });
}
