fn keep<T: 'static>(v: &mut Vec<T>, x: T) { v.push(x) }
fn main() { let mut v: Vec<&u8> = Vec::new(); let a = 1u8; keep(&mut v, &a); println!("{:?}", v); }
