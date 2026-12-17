fn f(s: &str) -> Box<dyn Fn() -> usize + '_> { Box::new(move || s.len()) }
fn g(s: &str) -> Box<dyn Fn() -> usize> { Box::new(move || s.len()) }
fn main() { println!("{}", f("a")()); }
