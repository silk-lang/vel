fn main() { let s = String::from("a"); let b: Box<dyn Fn() -> usize + 'static> = Box::new(|| s.len()); drop(b); drop(s); }
