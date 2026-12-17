async fn g() { let _x = Box::new(async { 1 }).await; }
fn main() { let _ = g(); }
