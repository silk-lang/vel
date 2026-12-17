fn wrap(b: Box<dyn Fn()>) -> Option<Box<dyn Fn()>> { Some(b) }
fn main() { let s = String::from("x"); let b = wrap(Box::new(|| println!("{}", s))); drop(s); if let Some(f) = b { f(); } }
