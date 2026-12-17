fn m(v: Option<String>) -> usize { let r; match v { Some(s) if { r = &s; true } => s.len() + r.len(), _ => 0 } }
fn main() { m(None); }
