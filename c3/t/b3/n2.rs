use std::any::Any;
fn main() { let s = String::from("a"); let r = &s; let b: Box<dyn Any> = Box::new(r); println!("{}", b.is::<&String>()); }
