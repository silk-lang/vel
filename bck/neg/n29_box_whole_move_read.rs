struct E { a: u8 } fn main() { let b = Box::new(E { a: 1 }); let c = b; println!("{} {}", c.a, b.a); }
