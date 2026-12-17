fn f<'a, T: 'a>(x: &'a T) -> impl Sized { x }
fn main() { f(&1); }
