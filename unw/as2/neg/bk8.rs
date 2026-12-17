async fn y() {}
fn main() { let mut n = 0; let f = async { n += 1; y().await; }; n += 1; drop(f); }
