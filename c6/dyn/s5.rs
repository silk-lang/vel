fn h(out: &mut Option<Box<dyn Fn() -> usize>>, s: &str) { *out = Some(Box::new(move || s.len())); }
fn main() {}
