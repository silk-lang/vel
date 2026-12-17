struct N<'a>(&'a u8);
fn main() { let mut x = 1u8; let mut d = N(&x); x = 2; d = N(&5); let _ = &d; println!("{}", x); }
