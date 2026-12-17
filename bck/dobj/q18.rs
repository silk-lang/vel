use std::fmt::Display;
fn show(items: &[Box<dyn Display>]) { for i in items { println!("{}", i); } }
fn main() { let n = 5; let v: Vec<Box<dyn Display>> = vec![Box::new(n), Box::new("x")]; show(&v); }
