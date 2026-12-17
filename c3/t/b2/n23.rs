fn f<'a>(o: &mut Option<&'a u8>) { let x = 1u8; *o = Some(&x); }
fn main() { let mut v = None; f(&mut v); println!("{:?}", v); }
