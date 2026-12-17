fn main() { let b = Box::new((String::from("a"), 5)); let s = b.0; let n = b.1; let r = &b.1; println!("{} {} {}", s, n, r); let t = &b; let _ = t; }
