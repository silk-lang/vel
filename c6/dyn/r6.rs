fn mk() -> Option<Box<dyn Fn() -> usize>> { None }
fn main() { let s = String::from("a"); let mut o = mk(); o = Some(Box::new(|| s.len())); println!("{}", o.map(|f| f()).unwrap_or(0)); }
