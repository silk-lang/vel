fn main() { let mut b = Box::new((String::from("a"), String::from("b"))); let s = b.0; b.0 = String::from("c"); println!("{} {} {}", s, b.0, b.1); }
