struct P { a: String, b: String }
fn main() { let bp = Box::new(P { a: "a".into(), b: "b".into() }); let x = bp.b; drop(bp); println!("{}", x); }
