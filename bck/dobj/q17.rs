fn main() { let s = String::from("a"); { let b: Box<dyn Fn() -> usize> = Box::new(|| s.len()); println!("{}", b()); } drop(s); }
