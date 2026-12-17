fn f(c: bool) { let v = vec![1u8]; drop(v); loop { if c { let w = vec![2u8]; drop(w); break; } println!("{}", v.len()); } }
fn main() { f(true) }
