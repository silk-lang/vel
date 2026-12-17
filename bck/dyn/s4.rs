fn f(x: Box<dyn Fn() -> i32 + 'static>) -> i32 { x() }
fn main() { let a = 5; println!("{}", f(Box::new(|| a + 1))); }
