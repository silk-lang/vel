use std::error::Error;
fn a() -> Result<u8, Box<dyn Error>> { Err("q")? }
fn main() { println!("{:?}", a()); }
