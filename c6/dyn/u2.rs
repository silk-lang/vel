struct W { b: Box<dyn Fn() -> usize> }
struct N(&'static str);
struct G<T>(T);
fn mk() -> W { W { b: Box::new(|| 3) } }
fn main() { let s = String::from("ab"); let g = G(Box::new(|| s.len()) as Box<dyn Fn() -> usize>); let w = mk(); let n = N("x"); println!("{} {} {}", (g.0)(), (w.b)(), n.0); }
