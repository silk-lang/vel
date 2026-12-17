fn mk(v: &mut Vec<u8>) -> impl FnMut() + '_ { || v.push(1) }
fn main() { let mut v = vec![1u8]; mk(&mut v)(); }
