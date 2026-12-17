fn mk() -> impl Fn() -> usize { let v = vec![1u8]; let r = &v; move || r.len() }
fn main() { let _ = mk(); }
