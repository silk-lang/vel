fn f<'a>(x: &'a i32) -> i32 { let y: Option<&'static i32> = Some(x); *y.unwrap() }
fn main() {}
