fn g() -> i32 { 5 } fn main() { let x: &'static i32 = &g(); println!("{}", x); }
