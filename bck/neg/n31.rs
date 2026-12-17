struct E { a: String } fn main() { let b = Box::new(E { a: String::new() }); drop(b); let x = &b.a; }
