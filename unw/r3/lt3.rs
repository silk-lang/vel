fn f<'a>(v: &'a u8) -> Box<dyn std::fmt::Debug + 'static> { Box::new(v) }
fn main() {}
