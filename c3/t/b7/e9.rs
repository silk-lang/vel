fn k(s: &str) -> Result<i32, std::num::ParseIntError> { let v: i32 = s.parse()?; Ok(v) }
fn main() { println!("{:?}", k("12")); }
