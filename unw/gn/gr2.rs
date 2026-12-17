fn m(v: Result<String, String>) -> String { match v { Ok(s) | Err(s) if { drop(s); true } => String::new(), _ => String::new() } }
fn main() { m(Ok("a".into())); }
