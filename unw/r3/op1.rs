fn f<'a>(v: &'a u8) -> impl Sized + 'static { v }
fn main() { let x = 1; let _ = f(&x); }
