fn mk(v: &Vec<u8>) -> impl Fn() -> usize + '_ { || (*v).len() }
fn mk2(v: &Vec<u8>) -> impl Fn() -> usize + '_ { || v[0] as usize }
fn mk3(v: &(u8, u8)) -> impl Fn() -> u8 + '_ { || v.0 }
fn main() { let v = vec![1u8]; let _ = mk(&v)(); let _ = mk2(&v)(); let _ = mk3(&(1, 2))(); }
