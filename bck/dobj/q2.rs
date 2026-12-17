fn mk<'a>(s: &'a String) -> Box<dyn Fn() + 'a> { Box::new(move || println!("{}", s)) }
fn take(b: Box<dyn Fn()>) { b() }
fn main() { let s = String::from("a"); let b = mk(&s); take(b); }
