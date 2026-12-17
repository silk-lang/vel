use std::rc::Rc;
fn spawn<F: std::future::Future + Send + 'static>(_f: F) {}
async fn yield_now() {}
async fn moved() { let rc = Rc::new(1); drop(rc); yield_now().await; }
async fn scoped() { { let rc = Rc::new(1); let _ = &rc; } yield_now().await; }
async fn shadow() { let x = Rc::new(1); let x = *x; yield_now().await; let _ = x; }
async fn temp() { let n = *Rc::new(1); yield_now().await; let _ = n; }
fn main() { spawn(moved()); spawn(scoped()); spawn(shadow()); spawn(temp()); }
