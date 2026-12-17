fn mk<F: Fn()>(f: F) -> Box<dyn Fn() + 'static> { loop {} }
fn main() { let s = String::from("a"); let b = mk(|| println!("{}", s)); drop(s); b(); }
