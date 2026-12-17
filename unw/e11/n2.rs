fn mk() -> impl Fn() -> usize { let v = vec![1]; let r = &v; || r.len() }
fn main() { let _ = mk(); }
