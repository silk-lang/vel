fn main() { let s = String::from("a"); let b = Box::new(|| s.len()) as Box<dyn Fn() -> usize + 'static>; println!("{}", b()); }
