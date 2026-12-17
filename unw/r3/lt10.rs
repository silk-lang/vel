struct S<'a>(&'a u8);
fn f<'a>(v: &'a u8) -> impl Sized + 'static { S(v) }
fn main() {}
