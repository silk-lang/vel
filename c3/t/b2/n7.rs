fn fill<'a>(out: &mut &'a str, s: &'a str) { *out = s; }
fn main() { let mut s = String::from("x"); let mut o: &str = ""; fill(&mut o, &s); s.push('y'); println!("{} {}", o, s); }
