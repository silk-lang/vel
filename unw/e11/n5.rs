fn f(v: &mut Vec<u8>) { let mut c = || v[0] = 1; c(); v.push(1); c(); }
fn main() { f(&mut vec![1]); }
