struct W<'a> { b: Box<dyn Fn() + 'a> }
fn main() { let s = String::from("a"); let w = W { b: Box::new(|| println!("{}", s)) }; (w.b)(); }
