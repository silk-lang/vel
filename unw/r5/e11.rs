fn mk(v: &Vec<u8>) -> impl Fn() -> usize + '_ { || v.len() }
fn mk2() -> impl Fn() -> usize { let v = vec![1u8]; move || v.len() }
fn main() { let v = vec![1u8]; let _ = mk(&v)(); let _ = mk2()(); }
