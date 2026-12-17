fn mk() -> Box<dyn Fn() -> usize> { Box::new(|| 1) }
fn main() { let s = String::from("a"); let mut v = Vec::new(); v.push(mk()); v.push(Box::new(|| s.len())); let t: usize = v.iter().map(|f| f()).sum(); println!("{}", t); drop(s); }
