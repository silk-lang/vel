fn put<'a>(v: &mut Vec<&'a u8>, r: &'a u8) { v.push(r); }
fn main() { let mut x = 1u8; let mut v = Vec::new(); put(&mut v, &x); x = 2; println!("{:?} {}", v, x); }
