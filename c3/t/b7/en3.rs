fn k(s: &str) -> Result<i32, u8> { let v = s.parse::<i32>()?; Ok(v) }
fn main() { let _ = k("1"); }
