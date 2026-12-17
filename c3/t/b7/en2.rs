fn k(s: &str) -> Result<i32, String> { let v: i32 = s.parse()?; Ok(v) }
fn main() { let _ = k("1"); }
