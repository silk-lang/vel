use std::error::Error;
use std::any::Any;
fn run(t: &str) -> Result<i32, Box<dyn Error>> { match t.parse::<i32>() { Ok(n) => Ok(n), Err(_) => Err(Box::new(std::fmt::Error)) } }
fn take(b: Box<dyn Fn() -> i32>) -> i32 { b() }
fn take_any(b: Box<dyn Any>) -> bool { b.is::<String>() }
fn take_short(b: Box<dyn Fn() -> i32 + '_>) -> i32 { b() }
fn main() {
    let s = String::from("12");
    println!("{:?}", run(&s).ok());
    let v = vec![1, 2, 3];
    println!("{}", take(Box::new(move || v.len() as i32)));
    let o = String::from("own");
    println!("{}", take_any(Box::new(o)));
    let mut z = 4;
    println!("{}", take_short(Box::new(|| z + 1)));
    z += 1;
    println!("{}", z);
    let r = std::thread::spawn(move || 3).join().unwrap();
    println!("{}", r);
}
