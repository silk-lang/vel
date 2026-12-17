fn keep<'a>(b: Box<dyn Fn() + 'a>) -> Box<dyn Fn() + 'a> { b }
fn main() { let s = String::from("a"); let b = keep(Box::new(|| println!("{}", s))); drop(s); b(); }
