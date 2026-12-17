fn get<'a>(s: &'a String) -> Box<dyn std::fmt::Debug + 'a> { Box::new(s) }
fn main() { let mut s = String::from("a"); let b = get(&s); s.push('x'); println!("{:?} {}", b, s); }
