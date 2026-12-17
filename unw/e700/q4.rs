fn f<'a>(x: &'a u8) -> impl Copy { x }
fn main() { f(&1); }
