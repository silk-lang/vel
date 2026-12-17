struct W { b: Box<dyn Fn() -> usize> }
struct N(&'static str);
enum E { A(Box<dyn Fn() -> usize>), B }
fn f(s: &str) -> usize { let w = W { b: Box::new(move || s.len()) }; (w.b)() }
fn g(s: &str) -> usize { let n = N(s); n.0.len() }
fn main() { let x = String::new(); let e = E::A(Box::new(|| x.len())); if let E::A(f) = e { f(); } let _ = E::B; }
