struct S(String);
fn main() { let s = S(String::new()); let a = [s; 2]; }
