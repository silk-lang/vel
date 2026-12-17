use std::error::Error;
fn a() -> Result<u8, Box<dyn Error>> { Err(5u8)? }
fn main() { let _ = a(); }
