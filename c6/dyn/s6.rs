fn g(s: &str) -> Option<Box<dyn Fn() -> usize>> { Some(Box::new(move || s.len())) }
fn main() {}
