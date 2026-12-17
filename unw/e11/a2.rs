fn mk2(v: &Vec<u8>) -> impl Fn() -> usize + '_ { || v[0] as usize }
fn main() { let v = vec![1u8]; let _ = mk2(&v)(); }
