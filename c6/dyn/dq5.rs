struct W { b: Box<dyn Fn()> }
fn main() { let s = String::from("a"); let w = W { b: Box::new(|| println!("{}", s)) }; (w.b)(); }
