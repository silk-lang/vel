fn mk() -> impl Fn() -> usize { let v = vec![1]; || v.len() }
fn main() { let _ = mk(); }
