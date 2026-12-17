fn g() -> Box<dyn Fn() -> usize> { let s = String::new(); Box::new(|| s.len()) }
fn main() {}
