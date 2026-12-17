fn f<'a>(v: &mut Vec<&'a u8>) { let x = 1u8; v.push(&x); }
fn main() { let mut v = Vec::new(); f(&mut v); println!("{:?}", v); }
