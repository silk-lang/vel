struct O { c: String }
fn f(o: &mut O) { let k = &o.c; o.c = String::new(); println!("{}", k); }
fn main() { let mut o = O { c: String::new() }; f(&mut o); }
