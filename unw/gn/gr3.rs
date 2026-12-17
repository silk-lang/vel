fn m(v: Result<String, String>) -> (String, Result<String, String>) { match v { Ok(s) | Err(s) if s.len() > 1 => (s, v), _ => (String::new(), v) } }
fn main() { m(Ok("a".into())); }
