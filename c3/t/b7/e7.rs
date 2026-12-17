use std::error::Error;
use std::fmt::Debug;
#[derive(Debug)] struct MyE(String);
impl From<std::num::ParseIntError> for MyE { fn from(t: std::num::ParseIntError) -> Self { MyE(format!("{:?}", t)) } }
fn g<E: Error + 'static>(r: Result<u8, E>) -> Result<u8, Box<dyn Error>> { Ok(r? + 1) }
fn h(r: Result<u8, std::num::ParseIntError>) -> Result<u8, MyE> { Ok(r?) }
fn k(s: &str) -> Result<i32, Box<dyn Error + Send + Sync>> { let v: i32 = s.parse()?; if v < 0 { Err(format!("neg {}", v))? } Ok(v) }
fn io() -> Result<(), Box<dyn Error>> { let e = std::io::Error::new(std::io::ErrorKind::Other, "io bad"); Err(e)?; Ok(()) }
fn main() {
    println!("{:?}", g::<std::fmt::Error>(Ok(1)).map_err(|e| e.to_string()));
    println!("{:?}", g::<std::fmt::Error>(Err(std::fmt::Error)).map_err(|e| e.to_string()));
    println!("{:?}", h("x".parse::<u8>()));
    for s in ["5", "-3", "q"] { match k(s) { Ok(v) => println!("ok {}", v), Err(e) => println!("err {} / {:?}", e, e) } }
    println!("{:?}", io().map_err(|e| e.to_string()));
}
