use std::any::Any;
fn f<T: Any + Send>(v: T) -> Box<dyn Any + Send> { Box::new(v) }
fn g<T: Any + Send + 'static>(v: T) -> Box<dyn Any + Send> { let b = Box::new(v); b }
fn h(v: Box<i32>) -> Box<dyn Any + Send> { v }
fn k(v: Box<i32>) -> Box<dyn Any> { v }
fn main() {
    println!("{:?}", f(3u8).downcast_ref::<u8>());
    println!("{:?}", g(String::from("s")).downcast_ref::<String>());
    println!("{:?}", h(Box::new(4)).downcast_ref::<i32>());
    println!("{:?}", k(Box::new(5)).downcast_ref::<i32>());
    let r = std::panic::catch_unwind(|| std::panic::resume_unwind(Box::new(6i32)));
    println!("{:?}", r.unwrap_err().downcast_ref::<i32>());
    let v: Vec<Box<dyn Any + Send>> = vec![Box::new(1i32), Box::new("x")];
    println!("{}", v.len());
}
