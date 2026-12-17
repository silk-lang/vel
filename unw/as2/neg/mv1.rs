fn main() { let v = vec![1]; drop(v); if std::env::args().len() > 5 { return; } println!("{}", v.len()); }
