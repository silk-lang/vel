fn mk() -> Box<dyn Fn() -> usize> { Box::new(|| 1) }
fn h(s: &str) -> usize { let mut v = vec![mk()]; v.push(Box::new(move || s.len())); v.iter().map(|f| f()).sum() }
fn main() { println!("{}", h("abc")); }
