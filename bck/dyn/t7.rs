fn get(_s: &String) -> Box<dyn std::fmt::Debug + 'static> { Box::new(5) }
fn main() { let mut s = String::from("a"); let b = get(&s); s.push('x'); println!("{:?} {}", b, s); }
