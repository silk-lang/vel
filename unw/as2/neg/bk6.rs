async fn y() {}
async fn g(v: Vec<u8>) { drop(v); y().await; println!("{}", v.len()); }
fn main() { let _ = g(vec![]); }
