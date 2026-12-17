fn f(x: &[&usize; 1]) -> usize { *x[0] }
fn main() { let s = String::from("ab"); println!("{}", f(&match (&s.len(),) { (a,) => [a] })); let n = f(&match (&s.len(), 1) { (a, _) => [a] }); println!("{n}"); }
