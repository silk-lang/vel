use std::error::Error;
fn k(s: &str) -> Result<i32, Box<dyn Error + Send + Sync>> { let v: i32 = s.parse()?; Ok(v) }
fn k2(s: &str) -> Result<i32, Box<dyn Error>> { let v: i32 = s.parse()?; Ok(v) }
fn main() { println!("{:?} {:?}", k("4").is_ok(), k2("x").is_ok()); }
