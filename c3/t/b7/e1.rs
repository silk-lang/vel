use std::error::Error;
use std::fmt;
#[derive(Debug)] struct MyErr(u8);
impl fmt::Display for MyErr { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "my{}", self.0) } }
impl Error for MyErr {}
fn a(n: u8) -> Result<u8, Box<dyn Error>> { if n == 0 { Err(MyErr(1))? } else if n == 1 { Err("str err")? } else if n == 2 { Err(String::from("string err"))? } Ok(n) }
fn b(n: u8) -> Result<u8, Box<dyn Error + Send + Sync>> { if n == 0 { Err(MyErr(2))? } else if n == 1 { Err("ss err")? } else if n == 2 { Err(format!("fmt {}", n))? } Ok(n) }
fn c() -> Box<dyn Error> { Box::<dyn Error>::from(std::borrow::Cow::Borrowed("cow")) }
fn main() {
    for i in 0..4 { match a(i) { Ok(v) => println!("ok {}", v), Err(e) => println!("err {} {:?}", e, e.to_string()) } }
    for i in 0..4 { match b(i) { Ok(v) => println!("ok {}", v), Err(e) => println!("err {}", e) } }
    let e: Box<dyn Error> = From::from("x"); println!("{} {:?}", e, e);
    let e2: Box<dyn Error + Send + Sync> = "y".into(); println!("{:?}", e2);
    println!("{}", c());
}
