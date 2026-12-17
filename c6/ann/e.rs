struct W<'a>(&'a i32);
fn f(x: &i32) -> i32 { let y: W<'static> = W(x); *y.0 }
fn g(x: &i32) -> i32 { let z = Some(x); let y: Option<&'static i32> = z; *y.unwrap() }
fn main() {}
