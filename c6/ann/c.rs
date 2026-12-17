fn h(x: &str) -> usize { let b: Box<dyn Fn() -> usize + 'static> = Box::new(move || x.len()); b() }
fn main() {}
