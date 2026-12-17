async fn y() {}
async fn g() { let mut v = vec![1]; let r = &v; y().await; println!("{}", r[0]); v.push(2); println!("{:?}", v); }
fn main() { let mut n = 0; let f = async { n += 1; y().await; }; drop(f); n += 1; let _ = g(); println!("{}", n); }
