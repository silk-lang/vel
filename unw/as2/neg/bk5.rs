async fn y() {}
async fn g() { let mut s = String::new(); let a = &mut s; y().await; let b = &mut s; a.push('x'); b.push('y'); }
fn main() { let _ = g(); }
