async fn y() {}
async fn m1(v: Option<String>) -> usize {
    match v {
        Some(s) if s.len() > 2 => { y().await; s.len() }
        Some(_) => 1,
        None => 0,
    }
}
fn m2(v: Option<String>) -> usize {
    loop {
    match v {
        Some(s) if s.len() > 2 => { return s.len(); }
        Some(_) => return 1,
        None => return 0,
    }
    }
}
fn main() { let _ = m1(None); let _ = m2(None); }
