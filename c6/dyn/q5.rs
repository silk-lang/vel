fn mk() -> Box<dyn Fn() -> usize> { Box::new(|| 1) }
fn main() { let s = String::from("a"); let mut v = vec![mk()]; v.push(Box::new(|| s.len())); println!("{}", v.len()); }
