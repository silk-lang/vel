fn mk(s: &String) -> Box<dyn Fn() + '_> { Box::new(move || println!("{}", s)) }
fn main() { let s = String::from("a"); let b = mk(&s); drop(s); b(); }
