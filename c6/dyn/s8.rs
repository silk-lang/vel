fn f() -> impl Fn() -> usize { let s = String::new(); || s.len() }
fn g() -> &'static str { let s = String::new(); &s }
fn main() {}
