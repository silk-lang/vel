fn take(b: Box<dyn Fn()>) { b() }
fn main() { let s = String::from("a"); take(Box::new(|| println!("{}", s))); }
