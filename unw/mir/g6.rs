fn m(v: Option<String>) -> usize { match v { Some(s) if s.len() > 2 => s.len(), Some(_) => 1, None => 0 } }
fn main() { m(None); }
