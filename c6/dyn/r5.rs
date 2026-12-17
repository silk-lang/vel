fn mk() -> Box<dyn Fn() -> usize> { Box::new(|| 1) }
fn main() { let mut b = mk(); { let s = String::from("a"); b = Box::new(|| s.len()); } println!("{}", b()); }
