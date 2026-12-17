enum E { A, B(i32) }
fn f() -> &'static E { &E::B(4) }
fn k() -> &'static E { &E::A }
fn main() { if let E::B(v) = f() { println!("{}", v); } if let E::A = k() { println!("a"); } }
