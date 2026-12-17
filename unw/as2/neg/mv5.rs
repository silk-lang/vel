async fn y() {}
async fn g(c: bool) { let v: Vec<u8>; if c { v = vec![1]; y().await; drop(v); } else { y().await; println!("{:?}", v); } }
fn main() { let _ = g(true); }
