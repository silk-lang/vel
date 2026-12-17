fn m(v: Option<String>) -> usize { match v { Some(ref s) if { drop(v); true } => 1, _ => 0 } }
fn main() { m(None); }
