fn m(v: Option<String>) -> usize { match v { Some(s) if { drop(s); true } => 1, _ => 0 } }
fn main() { m(None); }
