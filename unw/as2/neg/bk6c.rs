async fn g() { let v: Vec<u8> = vec![]; drop(v); println!("{}", v.len()); }
fn main() { let _ = g(); }
