fn h(out: &mut Vec<Box<dyn Fn() -> usize>>, s: &str) { out.push(Box::new(move || s.len())); }
fn main() {}
