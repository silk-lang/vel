use std::error::Error;
fn a() -> Result<u8, Box<dyn Error + Send + Sync>> { let r: Result<u8, std::fmt::Error> = Err(std::fmt::Error); Ok(r?) }
fn main() { println!("{:?}", a().is_err()); }
