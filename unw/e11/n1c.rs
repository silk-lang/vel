fn mk(v: &Vec<u8>) -> impl Iterator<Item = &u8> { v.iter() }
fn main() { let v = vec![1u8]; let _ = mk(&v).count(); }
