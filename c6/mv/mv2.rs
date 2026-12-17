fn take(s: String) {} fn main() { let s: String; if std::env::args().len() > 3 { s = String::new(); take(s); } else { take(s); } }
