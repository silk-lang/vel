use std::any::Any;
use std::fmt::Debug;
trait Shape: Debug { fn area(&self) -> f64; fn as_any(&self) -> &dyn Any; }
#[derive(Debug)] struct C(f64);
#[derive(Debug)] struct R(f64, f64);
impl Shape for C { fn area(&self) -> f64 { 3.0 * self.0 * self.0 } fn as_any(&self) -> &dyn Any { self } }
impl Shape for R { fn area(&self) -> f64 { self.0 * self.1 } fn as_any(&self) -> &dyn Any { self } }
fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(C(1.0)), Box::new(R(2.0, 3.0))];
    for s in &shapes { println!("{:?} {}", s, s.area()); }
    for s in &shapes { if let Some(r) = s.as_any().downcast_ref::<R>() { println!("rect {}", r.0); } }
    let total: f64 = shapes.iter().map(|s| s.area()).sum(); println!("{}", total);
    let anys: Vec<Box<dyn Any>> = vec![Box::new(5i32), Box::new("str"), Box::new(String::from("S"))];
    for a in &anys {
        if let Some(i) = a.downcast_ref::<i32>() { println!("i32 {}", i); }
        else if let Some(s) = a.downcast_ref::<&str>() { println!("&str {}", s); }
        else { println!("other is_string={}", a.is::<String>()); }
    }
    let b: Box<dyn Any> = Box::new(9u8);
    match b.downcast::<u8>() { Ok(v) => println!("u8 {}", v), Err(_) => println!("no") }
    let dbg: Box<dyn Debug> = Box::new(vec![Some(1)]); println!("{:?}", dbg);
    let f: Box<dyn Fn() -> Box<dyn Shape>> = Box::new(|| Box::new(C(2.0)));
    println!("{}", f().area());
    let list: Option<Box<(i32, Option<Box<(i32, Option<Box<()>>)>>)>> = Some(Box::new((1, Some(Box::new((2, None))))));
    println!("{:?}", list);
    let mut bb = Box::new([0u8; 4]); bb[2] = 1; println!("{:?}", bb);
    let sl: Box<[String]> = vec!["a".into(), "b".into()].into_boxed_slice(); println!("{:?}", sl);
    let v: Vec<String> = sl.into_vec(); println!("{}", v.len());
}
