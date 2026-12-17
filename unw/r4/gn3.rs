fn m(v: Option<String>) -> usize { let n = match v { Some(s) if s.len() > 1 => s.len(), _ => 0 }; n + v.map(|x| x.len()).unwrap_or(0) }
fn main() { m(None); }
