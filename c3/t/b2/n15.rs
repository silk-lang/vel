fn gen<T: Clone>(v: &mut Vec<T>, x: &T) { v.push(x.clone()); }
fn main() { let mut x = 1u8; let r = &x; let mut v: Vec<&u8> = Vec::new(); gen(&mut v, &r); x = 2; println!("{:?} {}", v, x); }
