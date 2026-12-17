struct E { a: u8 } fn main() { let b = Box::new(E { a: 1 }); let x = *b; println!("{} {}", x.a, b.a); }
