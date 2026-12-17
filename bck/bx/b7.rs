struct P { a: String, b: Box<(String, String)> }
fn main() { let bp = Box::new(P { a: "a".into(), b: Box::new(("x".into(), "y".into())) }); let x = bp.b.0; let y = bp.b.1; let w = bp.a; println!("{} {} {}", x, y, w); }
