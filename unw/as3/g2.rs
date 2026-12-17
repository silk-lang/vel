async fn y() {}
async fn m1(v: Option<String>) -> usize {
    match v {
        Some(s) if s.len() > 2 => { s.len() }
        Some(_) => 1,
        None => 0,
    }
}
fn main() { let _ = m1(None); let w: Option<String> = None; let _ = async move { match w { Some(s) if s.len() > 2 => s.len(), Some(_) => 1, None => 0 } }; }
