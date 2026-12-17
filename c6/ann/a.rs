fn f(x: &i32) -> i32 { let y: &'static i32 = x; *y }
fn main() { println!("{}", f(&1)); }
