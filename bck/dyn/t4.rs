fn keep(b: Box<dyn Fn() + 'static>) -> Box<dyn Fn() + 'static> { b }
fn main() { let s = String::from("a"); let b = keep(Box::new(|| println!("{}", s))); drop(s); b(); }
