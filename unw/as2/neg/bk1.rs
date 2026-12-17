async fn y() {}
async fn g() { let mut v = vec![1]; let r = &v; y().await; v.push(2); println!("{}", r[0]); }
fn main() { let _ = g(); }
