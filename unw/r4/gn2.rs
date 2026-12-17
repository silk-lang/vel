fn m(v: Option<String>) -> usize { match v { Some(mut s) if { s.push('a'); true } => s.len(), _ => 0 } }
fn main() { m(None); }
