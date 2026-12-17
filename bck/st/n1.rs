fn g(x: &'static str) -> usize { x.len() }
fn main() { println!("{}", g(&String::from("a"))); }
