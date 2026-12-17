async fn g() { let mut f = async { 1 }; let _x = (&mut f).await; }
fn main() { let _ = g(); }
