fn mk2() -> impl Fn() -> usize { let v = vec![1u8]; move || v.len() }
fn main() { let _ = mk2()(); }
