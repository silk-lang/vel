struct P { a: String, b: String }
fn main() { let c = std::env::args().count() > 3; let bp = Box::new(P { a: "a".into(), b: "b".into() }); if c { let x = bp.b; println!("{}", x); } println!("{}", bp.a); }
