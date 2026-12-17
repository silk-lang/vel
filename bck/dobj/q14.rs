fn make() -> Box<dyn Fn() -> usize> { Box::new(|| 0) }
fn main() { let mut b = make(); let s = String::from("a"); b = Box::new(|| s.len()); drop(s); println!("{}", b()); }
