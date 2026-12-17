use std::fmt::Debug;
fn main() { let b = Box::new(5) as Box<dyn Debug>; println!("{:?}", b); }
