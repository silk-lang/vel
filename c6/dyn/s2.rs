fn h(out: &mut Vec<Box<dyn Fn() -> usize>>) { let s = String::new(); out.push(Box::new(|| s.len())); }
fn main() {}
