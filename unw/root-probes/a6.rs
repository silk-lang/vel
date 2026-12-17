fn mk(v: &mut Vec<u8>) -> impl Fn() -> usize + '_ { || v.len() }
fn main() { let mut v = vec![1u8]; mk(&mut v)(); }
