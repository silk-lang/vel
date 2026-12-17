async fn y() {}
async fn g() -> usize { let f = y(); f.await; f.await; 0 }
fn main() { let _ = g(); }
