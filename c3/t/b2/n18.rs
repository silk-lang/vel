struct S<'a> { v: Vec<&'a u8> }
fn main() { let mut x = 1u8; let mut s = S { v: vec![] }; { let r = &mut s.v; r.push(&x); } x = 2; println!("{}", s.v.len()); }
