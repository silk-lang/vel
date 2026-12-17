fn mk() -> impl Fn() -> usize { let v = vec![1]; let c = || v.len(); c }
fn main() { let _ = mk(); }
