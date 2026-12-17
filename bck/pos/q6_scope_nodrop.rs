struct N<'a>(&'a String, Vec<u8>);
fn main() { let d; { let s = String::new(); d = N(&s, vec![1]); } let v: Vec<&String>; { let s = String::new(); v = vec![&s]; } }
