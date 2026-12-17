fn f(x: &'static i32) -> i32 { *x }
fn main() { let a = 5; println!("{}", f(&a)); }
