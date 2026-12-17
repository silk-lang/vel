fn mk(v: &Vec<u8>) -> impl Fn() -> usize + '_ { || Vec::len(v) }
fn main() { let v = vec![1u8]; let _ = mk(&v)(); }
