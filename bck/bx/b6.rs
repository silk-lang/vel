struct P { a: String, b: Box<(String, String)> }
fn main() { let bp = Box::new(P { a: "a".into(), b: Box::new(("x".into(), "y".into())) }); let x = bp.b.0; println!("{} {} {}", x, bp.b.1, bp.a); let z = bp.b.0; println!("{}", z); }
