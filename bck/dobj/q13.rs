fn make() -> Option<Box<dyn Fn() -> usize>> { None }
fn main() { let mut o = make(); let s = String::from("a"); o = Some(Box::new(|| s.len())); drop(s); println!("{}", o.unwrap()()); }
