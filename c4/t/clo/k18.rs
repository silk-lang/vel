fn main() { let mut s = String::new(); let mut push = |x: &str| s.push_str(x); push("a"); push("b"); drop(push); println!("{s}"); }
