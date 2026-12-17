fn make_vec() -> Vec<Box<dyn Fn() -> usize>> { Vec::new() }
fn main() { let mut v = make_vec(); let s = String::from("a"); v.push(Box::new(|| s.len())); drop(s); println!("{}", v[0]()); }
