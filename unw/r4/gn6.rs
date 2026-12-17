fn m(v: Option<String>) -> String { match v { Some(s) | Some(s) if s.len() > 1 => s, _ => String::new() } }
fn m2(v: Result<String, String>) -> String { match v { Ok(s) | Err(s) if s.len() > 1 => s, Ok(_) => "o".into(), Err(e) => e } }
fn main() { m(None); m2(Ok("a".into())); }
