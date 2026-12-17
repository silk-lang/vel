enum E { A, C { v: i32 } }
fn f() -> &'static E { &E::C { v: 3 } }
fn main() { if let E::C { v } = f() { println!("{}", v); } }
