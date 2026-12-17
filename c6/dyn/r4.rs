fn mk() -> Box<dyn Fn() -> usize> { Box::new(|| 1) }
fn main() { let s = String::from("a"); let mut b = mk(); println!("{}", b()); b = Box::new(|| s.len()); println!("{}", b()); }
