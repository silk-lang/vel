fn f<'a>(v: &'a u8) -> impl Sized + 'static { let w = (1, v); w }
fn main() {}
