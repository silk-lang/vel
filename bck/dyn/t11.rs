struct W<'a>(&'a String);
fn mk(w: W) -> Box<dyn std::fmt::Debug + 'static> { Box::new(w.0.len()) }
fn main() { let s = String::from("a"); let b = mk(W(&s)); drop(s); println!("{:?}", b); }
