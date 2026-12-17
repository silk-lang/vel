async fn y() {}
async fn g() { let v: Vec<u8> = vec![]; drop(v); y().await; println!("{}", v.len()); }
fn main() { let _ = g(); }
