fn f<'a>(x: &'a i32) -> i32 { let y: (&'static i32,) = (x,); *y.0 }
fn main() {}
