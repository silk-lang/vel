fn f(r: &String) { *r = String::new(); }
fn main() { f(&String::new()); }
