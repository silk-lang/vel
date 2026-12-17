fn take(s: String) {} fn main() { let s: String; let c = std::env::args().len() > 3; if c { s = String::new(); take(s); } take(s); }
