use std::error::Error;
fn main() { fn a() -> Result<u8, Box<dyn Error>> { let r: Result<u8, std::fmt::Error> = Err(std::fmt::Error); Ok(r?) } println!("{:?}", a().is_err()); }
