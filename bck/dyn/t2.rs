fn main() { let s = String::from("a"); let b: Box<dyn Fn() + 'static> = Box::new(|| println!("{}", s)); drop(s); b(); }
