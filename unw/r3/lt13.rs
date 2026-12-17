fn f<'a>(x: &'a Vec<u8>) -> Option<&'static u8> { x.first() }
fn main() {}
