use std::rc::Rc;
fn spawn<F: std::future::Future + Send + 'static>(_f: F) {}
async fn yield_now() {}
async fn ok() -> u32 { let x = 5; yield_now().await; x }
async fn bad() { let rc = Rc::new(1); yield_now().await; let _ = &rc; }
fn main() { spawn(ok()); spawn(async { let v = vec![1]; yield_now().await; v.len() }); spawn(bad()); }
