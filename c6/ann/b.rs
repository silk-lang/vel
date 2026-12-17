fn f(x: &'static i32) -> i32 { let y: &'static i32 = x; *y }
fn g<'a>(x: &'a str) -> usize { let y: &'a str = x; y.len() }
fn h(x: &str) -> usize { let b: Box<dyn Fn() -> usize> = Box::new(move || x.len()); b() }
fn main() { println!("{} {} {}", f(&1), g("ab"), h("abc")); }
