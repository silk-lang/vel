fn mk() -> (Box<dyn Fn() -> usize>, u8) { let v = vec![1]; (Box::new(|| v.len()), 1) }
fn main() { let _ = mk(); }
