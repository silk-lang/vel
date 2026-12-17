fn m(v: Option<String>) -> usize { match v { Some(s) if { let t = s; t.len() > 0 } => 1, _ => 0 } }
fn main() { m(None); }
