fn f<'a, 'b>(v: &'a u8) -> impl Sized + 'b { v }
fn main() {}
