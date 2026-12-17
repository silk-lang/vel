use std::error::Error;
fn main() { let e: Box<dyn Error> = From::from(std::fmt::Error); println!("{:?}", e); let r: Result<u8, Box<dyn Error>> = Err(std::fmt::Error).map_err(|e| e.into()); println!("{:?}", r); }
